use std::process::Command;

#[path = "build/version.rs"]
mod version;

fn main() {
    println!("cargo:rerun-if-changed=assets/app.rc");
    println!("cargo:rerun-if-changed=assets/icon.ico");
    embed_resource::compile("assets/app.rc", embed_resource::NONE)
        .manifest_optional()
        .unwrap();

    println!("cargo:rerun-if-changed=build/version.rs");
    let describe = git(&["describe", "--tags", "--long", "--dirty", "--match", "v*"]);
    // Run again on a new commit, tag or checkout (HEAD, the refs, the index) and on edits to
    // the sources, so the commit and `.dirty` stay current. Edits to other files (docs)
    // do not rebuild; their `.dirty` shows on the next build.
    for path in ["HEAD", "index", "packed-refs", "refs/tags", "refs/heads"] {
        if let Some(p) = git(&["rev-parse", "--git-path", path]) {
            println!("cargo:rerun-if-changed={}", p.trim());
        }
    }
    for path in ["src", "Cargo.toml", "Cargo.lock"] {
        println!("cargo:rerun-if-changed={path}");
    }
    let version = version::app_version(
        &std::env::var("CARGO_PKG_VERSION").unwrap(),
        describe.as_deref(),
    );
    println!("cargo:rustc-env=ZEPHON_VERSION={version}");
}

/// The trimmed output of a successful git command, else `None`.
fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8(out.stdout).ok())
        .flatten()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}
