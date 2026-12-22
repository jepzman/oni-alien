//! Book 4, chapter 12: one version for the whole system, and every place that states it agrees. A release that
//! forgets one of them ships a till that reports the wrong version, and the minimum-version check then misjudges it.
use std::path::Path;

fn read(path: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

fn json_version(path: &str) -> String {
    let value: serde_json::Value = serde_json::from_str(&read(path)).unwrap();
    value["version"].as_str().unwrap().to_owned()
}

// ANCHOR: agree
#[test]
fn every_place_that_states_the_version_agrees() {
    let version = env!("CARGO_PKG_VERSION"); // the workspace's [workspace.package] version
    let changelog = read("../../CHANGELOG.md");
    let released = changelog
        .lines()
        .filter_map(|l| l.strip_prefix("## ["))
        .map(|l| l.split(']').next().unwrap())
        .find(|v| *v != "Unreleased")
        .expect("a released version in CHANGELOG.md");
    assert_eq!(
        pos_till_lib::VERSION,
        version,
        "the till's own idea of its version"
    );
    assert_eq!(
        json_version("../pos-till/tauri.conf.json"),
        version,
        "the installers' and updater's version"
    );
    assert_eq!(
        json_version("../pos-till/ui/package.json"),
        version,
        "the till's page"
    );
    assert_eq!(released, version, "the newest entry in CHANGELOG.md");
}
// ANCHOR_END: agree
