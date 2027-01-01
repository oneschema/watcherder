fn main() {
	embed_resource::compile("watcherder-manifest.rc", embed_resource::NONE)
		.manifest_optional()
		.unwrap();

	watcherder_bosion::gather();

	if std::env::var("CARGO_FEATURE_EYRA").is_ok() {
		println!("cargo:rustc-link-arg=-nostartfiles");
	}
}
