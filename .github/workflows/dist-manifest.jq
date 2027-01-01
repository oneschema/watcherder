{
  dist_version: "0.0.2",
  releases: [{
    app_name: "watcherder",
    app_version: $version,
    changelog_title: "CLI \($version)",
    artifacts: [ $files | split("\n") | .[] | {
      name: .,
      kind: (if (. | test("[.](deb|rpm)$")) then "installer" else "executable-zip" end),
      target_triples: (. | [capture("watcherder-[^-]+-(?<target>[^.]+)[.].+").target]),
      assets: ([[
        {
          kind: "executable",
          name: (if (. | test("windows")) then "watcherder.exe" else "watcherder" end),
          path: "\(
            capture("(?<dir>watcherder-[^-]+-[^.]+)[.].+").dir
          )\(
            if (. | test("windows")) then "\\watcherder.exe" else "/watcherder" end
          )",
        },
        (if (. | test("[.](deb|rpm)$")) then null else {kind: "readme", name: "README.md"} end),
        (if (. | test("[.](deb|rpm)$")) then null else {kind: "license", name: "LICENSE"} end)
      ][] | select(. != null)])
    } ]
  }]
}
