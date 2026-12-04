//! The guide names one version (ADR-224): the one it announces, installs,
//! sets in `MIMORYA_VERSION` and updates to, so that the commit a version is
//! laid on has its own guide extract that very version; going back names an
//! earlier one, and the guide names no other.

use regex::Regex;

use super::stack::repository;

/// A version as a tag names it, without its `v`: `0.1.0` or `0.1.0-beta.3`.
const VERSION: &str = r"(\d+\.\d+\.\d+(?:-[a-z]+\.\d+)?)";

/// Each version the guide names where the pattern places one.
fn named(guide: &str, pattern: &str) -> Vec<String> {
    let pattern = pattern.replace("{version}", VERSION);
    Regex::new(&pattern)
        .unwrap()
        .captures_iter(guide)
        .map(|found| found[1].to_string())
        .collect()
}

/// Which of two versions comes first: numbers, then a pre-release before its
/// release, then pre-releases by their label (`alpha`, `beta`, `rc`) and
/// number.
fn precedence(version: &str) -> (Vec<u32>, bool, String, u32) {
    let (core, pre) = match version.split_once('-') {
        Some((core, pre)) => (core, Some(pre)),
        None => (version, None),
    };
    let numbers = core.split('.').map(|n| n.parse().unwrap()).collect();
    match pre.and_then(|pre| pre.split_once('.')) {
        Some((label, number)) => (numbers, false, label.to_string(), number.parse().unwrap()),
        None => (numbers, true, String::new(), 0),
    }
}

#[test]
fn the_guide_installs_and_updates_to_the_version_it_announces() {
    let guide = repository("docs/INSTALLATION.md");
    let announced = named(&guide, r"à une version donnée : `v{version}`");
    assert_eq!(announced.len(), 1, "the guide announces its version once");
    let version = &announced[0];
    for (step, pattern) in [
        ("the clone", r"git clone --branch v{version} "),
        (
            "MIMORYA_VERSION",
            r"\| `MIMORYA_VERSION` +\| `{version}` +\|",
        ),
        ("the update", r"\n +git checkout v{version}\n"),
    ] {
        assert_eq!(
            named(&guide, pattern),
            std::slice::from_ref(version),
            "{step} names the version the guide announces"
        );
    }
    let back = named(&guide, r"\(`git checkout v{version}`\)");
    assert_eq!(back.len(), 1, "going back names one version");
    assert!(
        precedence(&back[0]) < precedence(version),
        "going back names a version before {version}, not {}",
        back[0]
    );
    // Nowhere else does it name another: every tag (`v…`) and every
    // pre-release it writes is the announced version, but going back. A
    // tool's own version (`2.16.0`) or an address is neither.
    let others: Vec<String> = Regex::new(&format!(r"\bv?{VERSION}"))
        .unwrap()
        .captures_iter(&guide)
        .filter(|found| found[0].starts_with('v') || found[1].contains('-'))
        .map(|found| found[1].to_string())
        .filter(|named| named != version)
        .collect();
    assert_eq!(
        others, back,
        "the guide names no version but its own and going back"
    );
}

#[test]
fn versions_come_in_their_order() {
    let mut versions = [
        "0.2.0",
        "0.1.0",
        "0.1.0-rc.1",
        "0.1.0-beta.10",
        "0.1.0-beta.2",
        "0.1.0-alpha.3",
    ];
    versions.sort_by_key(|version| precedence(version));
    assert_eq!(
        versions,
        [
            "0.1.0-alpha.3",
            "0.1.0-beta.2",
            "0.1.0-beta.10",
            "0.1.0-rc.1",
            "0.1.0",
            "0.2.0"
        ]
    );
}
