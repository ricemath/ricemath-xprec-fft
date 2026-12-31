//! On Linux the shared library has the SONAME lib<name>.so, and a program linked with its full path needs only the short name.
#![cfg(target_os = "linux")]

#[cfg(test)]
use std::path::PathBuf;
#[cfg(test)]
use std::process::Command;

// Finds the already-built shared library for native and emulated Cargo layouts.
#[cfg(test)]
fn shared_library() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("XPRECFFT_SHARED_LIBRARY").map(PathBuf::from) {
        if path.is_file() {
            return Some(path);
        }
    }
    let configured = std::env::var_os("CARGO_TARGET_DIR")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from);
    let target_dir = configured.unwrap_or_else(|| {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("C package has a workspace parent")
            .join("target")
    });
    let mut roots = vec![target_dir.clone()];
    let target = option_env!("TARGET");
    if let Some(target) = target {
        roots.insert(0, target_dir.join(target));
    }
    let name = "libricemath_xprec_fft_capi.so";
    for root in roots {
        for profile in ["release", "debug"] {
            let direct = root.join(profile).join(name);
            if direct.is_file() {
                return Some(direct);
            }
            let build = root.join(profile).join("build");
            if let Ok(packages) = std::fs::read_dir(build) {
                for package in packages.flatten() {
                    let path = package.path().join("out").join(name);
                    if path.is_file() {
                        return Some(path);
                    }
                }
            }
        }
    }
    // Cargo may run the test from the package directory with a custom target dir.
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
        println!("shared C library is not available for musl or cross target; skipping soname check");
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
