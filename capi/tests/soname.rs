//! On Linux the shared library has the SONAME lib<name>.so, and a program linked with its full path needs only the short name.
#![cfg(target_os = "linux")]

#[cfg(test)]
use std::path::PathBuf;
#[cfg(test)]
use std::process::Command;

// Finds the already-built shared library in Cargo target layouts.
#[cfg(test)]
fn shared_library() -> Option<PathBuf> {
    let target_dir = std::env::var_os("CARGO_TARGET_DIR")
        .filter(|value| !value.is_empty())
        .map_or_else(
            || {
                PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                    .parent()
                    .expect("C package has a workspace parent")
                    .join("target")
            },
            PathBuf::from,
        );
    let name = "libricemath_xprec_fft_capi.so";
    let mut roots = Vec::new();
    if let Some(target) = option_env!("TARGET") {
        roots.push(target_dir.join(target));
    }
    roots.push(target_dir);
    for root in roots {
        for profile in ["release", "debug"] {
            let path = root.join(profile).join(name);
            if path.is_file() {
                return Some(path);
            }
        }
    }
    let release = PathBuf::from("release").join(name);
    release.is_file().then_some(release)
}

#[cfg(test)]
fn may_skip_missing_library() -> bool {
    cfg!(target_env = "musl") || option_env!("HOST") != option_env!("TARGET")
}

#[cfg(test)]
fn required_shared_library() -> Option<PathBuf> {
    let library = shared_library();
    if library.is_none() && may_skip_missing_library() {
        println!(
            "shared C library is not available for musl or cross target; skipping soname check"
        );
        return None;
    }
    assert!(library.is_some(), "shared C library is missing");
    library
}

#[cfg(test)]
fn readelf_dynamic(path: &std::path::Path) -> String {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .unwrap();
    assert!(out.status.success());
    String::from_utf8(out.stdout).unwrap()
}

#[test]

fn soname_is_the_short_name() {
    let Some(lib) = required_shared_library() else {
        return;
    };
    let text = readelf_dynamic(&lib);
    assert!(
        text.contains("Library soname: [libricemath_xprec_fft_capi.so]"),
        "{text}"
    );
}

#[test]

fn program_linked_by_full_path_needs_short_name() {
    let Some(lib) = required_shared_library() else {
        return;
    };
    let dir = std::env::temp_dir().join(format!("soname-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let src = dir.join("main.c");
    std::fs::write(&src, "int main(void) { return 0; }\n").unwrap();
    let prog = dir.join("prog");
    let status = Command::new("cc")
        .arg(&src)
        .arg("-Wl,--no-as-needed")
        .arg(&lib)
        .arg("-lm")
        .arg("-o")
        .arg(&prog)
        .status()
        .unwrap();
    assert!(status.success());
    let text = readelf_dynamic(&prog);
    let needed: Vec<&str> = text.lines().filter(|l| l.contains("(NEEDED)")).collect();
    assert!(
        needed
            .iter()
            .any(|l| l.ends_with("Shared library: [libricemath_xprec_fft_capi.so]")),
        "{text}"
    );
    assert!(
        needed.iter().all(|l| !l.contains('/')),
        "a NEEDED entry has a folder: {needed:?}"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}
