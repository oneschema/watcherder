use std::{
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

use gander::{Changes, FileKind, Gander, OnFresh, Query, RelPath, RemovalReason, Subscription};
use miette::{miette, IntoDiagnostic, Result, WrapErr};
use watcherder::{WatchedPath, Watcherder};
use watcherder_events::{
	filekind::{FileEventKind, ModifyKind, RemoveKind},
	Event, FileType, Priority, Source, Tag,
};

pub async fn subscribe(paths: &[WatchedPath]) -> Result<(PathBuf, Subscription)> {
	let path = watch_root(paths)?;
	let gander = Gander::connect_watchgoose()
		.await
		.into_diagnostic()
		.wrap_err("Cannot connect to WatchGoose")?;
	let root = gander
		.watch(path)
		.await
		.into_diagnostic()
		.wrap_err_with(|| format!("WatchGoose cannot watch {}", path.display()))?;
	let mut subscription = root.subscribe(
		Query {
			on_fresh: OnFresh::OmitFiles,
			..Query::default()
		},
		Duration::ZERO,
	);
	subscription
		.next()
		.await
		.into_diagnostic()
		.wrap_err_with(|| {
			format!(
				"Cannot establish WatchGoose baseline for {}",
				path.display()
			)
		})?;
	Ok((root.path().to_owned(), subscription))
}

fn watch_root(paths: &[WatchedPath]) -> Result<&Path> {
	let [path] = paths else {
		return Err(miette!(
			"The WatchGoose backend requires exactly one watched directory"
		));
	};
	if *path != WatchedPath::recursive(path.as_ref()) {
		return Err(miette!("The WatchGoose backend requires a recursive watch"));
	}
	Ok(path.as_ref())
}

pub async fn forward(
	root: PathBuf,
	mut subscription: Subscription,
	wx: Arc<Watcherder>,
) -> Result<()> {
	loop {
		let result = subscription
			.next()
			.await
			.into_diagnostic()
			.wrap_err_with(|| format!("WatchGoose subscription failed for {}", root.display()))?;
		for event in delta_events(&root, result.changes)? {
			wx.send_event(event, Priority::Normal).await?;
		}
	}
}

fn delta_events(root: &Path, changes: Changes) -> Result<impl Iterator<Item = Event> + '_> {
	let Changes::Delta { changed, removed } = changes else {
		return Err(miette!(
			"WatchGoose lost incremental changes for {}; a fresh result requires restarting the watcher",
			root.display()
		));
	};
	// Direct child changes can also change root metadata. Watcherder whitelists
	// the root itself, so forwarding both would bypass filters on the child.
	let changed = changed
		.into_iter()
		.filter(|file| !file.path.is_root())
		.map(|file| {
			file_event(
				root,
				&file.path,
				FileEventKind::Modify(ModifyKind::Any),
				file.state.stat().map(|stat| file_type(stat.kind)),
			)
		});
	let removed = removed
		.into_iter()
		.filter(|file| !file.path.is_root())
		.map(|file| {
			let stat = match &file.reason {
				RemovalReason::Gone { last_known } | RemovalReason::Unreachable { last_known } => {
					last_known.as_ref()
				}
				RemovalReason::Filtered { stat } => Some(stat),
			};
			file_event(
				root,
				&file.path,
				FileEventKind::Remove(RemoveKind::Any),
				stat.map(|stat| file_type(stat.kind)),
			)
		});
	Ok(changed.chain(removed))
}

fn file_type(kind: FileKind) -> FileType {
	match kind {
		FileKind::File => FileType::File,
		FileKind::Dir => FileType::Dir,
		FileKind::Symlink => FileType::Symlink,
		_ => FileType::Other,
	}
}

fn file_event(
	root: &Path,
	path: &RelPath,
	kind: FileEventKind,
	file_type: Option<FileType>,
) -> Event {
	Event {
		tags: vec![
			Tag::Source(Source::Filesystem),
			Tag::Path {
				path: root.join(path.to_path_buf()),
				file_type,
			},
			Tag::FileEventKind(kind),
		],
		..Event::default()
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use gander::{Errno, FileState, PathState, RemovedPath};

	#[test]
	fn requires_one_recursive_watch_root() {
		let root = WatchedPath::recursive("src");
		assert_eq!(
			watch_root(std::slice::from_ref(&root)).unwrap(),
			Path::new("src")
		);
		assert!(watch_root(&[]).is_err());
		assert!(watch_root(&[root, WatchedPath::recursive("tests")]).is_err());
		assert!(watch_root(&[WatchedPath::non_recursive("src")]).is_err());
	}

	#[test]
	fn maps_a_delta_to_tagged_events() {
		let temp = tempfile::tempdir().unwrap();
		let root = temp.path();
		let clock = "c:0000000000000000:1".parse().unwrap();
		let file = FileState {
			path: RelPath::normalize(b"src/changed.py").unwrap(),
			state: PathState::Unknown {
				error: Errno::from_unix(5),
			},
			created: clock,
			changed: clock,
		};
		let changes = Changes::Delta {
			changed: vec![
				FileState {
					path: RelPath::root(),
					..file.clone()
				},
				file,
			],
			removed: vec![RemovedPath {
				path: RelPath::normalize(b"src/removed.py").unwrap(),
				reason: RemovalReason::Gone { last_known: None },
				created: clock,
				changed: clock,
			}],
		};
		let events: Vec<_> = delta_events(root, changes).unwrap().collect();
		assert_eq!(events.len(), 2);
		for (event, (path, kind)) in events.iter().zip([
			("src/changed.py", FileEventKind::Modify(ModifyKind::Any)),
			("src/removed.py", FileEventKind::Remove(RemoveKind::Any)),
		]) {
			assert_eq!(
				event.tags,
				[
					Tag::Source(Source::Filesystem),
					Tag::Path {
						path: root.join(path),
						file_type: None
					},
					Tag::FileEventKind(kind),
				],
			);
		}
	}

	#[test]
	fn empty_deltas_emit_nothing_and_fresh_results_fail() {
		let root = Path::new("root");
		let empty = Changes::Delta {
			changed: Vec::new(),
			removed: Vec::new(),
		};
		assert_eq!(delta_events(root, empty).unwrap().count(), 0);
		assert!(delta_events(root, Changes::Fresh { files: Vec::new() }).is_err());
		assert!(delta_events(root, Changes::FreshWithoutFiles).is_err());
	}
}
