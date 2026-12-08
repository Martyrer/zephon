// Shared by build.rs and the unit tests in src/lib.rs, so the version rule is tested.

/// The version the app shows. A build of a release commit is the plain `version` from
/// Cargo.toml. Any other build adds the commits since the last release tag and the commit,
/// such as `1.0.1+3.g780ceb5`, and `.dirty` when the work tree has changes, so two local
/// builds never look the same. `describe` is the output of
/// `git describe --tags --long --dirty --match v*` (`v1.0.0-3-g780ceb5-dirty`), or `None`
/// when git or the tags are missing (a shallow CI checkout): then the plain version.
pub fn app_version(version: &str, describe: Option<&str>) -> String {
    let Some(describe) = describe.map(str::trim) else {
        return version.to_string();
    };
    let (describe, dirty) = match describe.strip_suffix("-dirty") {
        Some(rest) => (rest, true),
        None => (describe, false),
    };
    // The tag itself may contain '-' (v1.0.0-beta), so split from the right.
    let mut parts = describe.rsplitn(3, '-');
    let (Some(sha), Some(count), Some(tag)) = (parts.next(), parts.next(), parts.next()) else {
        return version.to_string();
    };
    let (Some(sha), Ok(count)) = (sha.strip_prefix('g'), count.parse::<u32>()) else {
        return version.to_string();
    };
    if count == 0 && !dirty && tag.strip_prefix('v') == Some(version) {
        return version.to_string();
    }
    let dirty = if dirty { ".dirty" } else { "" };
    format!("{version}+{count}.g{sha}{dirty}")
}
