//! On Linux the shared library has the SONAME lib<name>.so, and a program linked with its full path needs only the short name.

#[cfg(all(test, target_os = "linux"))]
use std::path::PathBuf;
#[cfg(all(test, target_os = "linux"))]
use std::process::Command;

// Asks cargo where it puts the cdylib: `cargo test` does not build it, and the
// target folder can be set outside the package.
#[cfg(all(test, target_os = "linux"))]
fn shared_library() -> PathBuf {
    let out = Command::new(env!("CARGO"))
        .args([
            "build",
            "--offline",
            "--locked",
            "-p",
            "ricemath-xprec-fft-capi",
            "--lib",
            "--message-format=json",
        ])
        .output()
        .unwrap();
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    let line = text
        .lines()
        .find(|l| l.contains("compiler-artifact") && l.contains(".so\""))
        .unwrap();
    let end = line.find(".so\"").unwrap() + 3;
    let start = line[..end].rfind('"').unwrap() + 1;
    PathBuf::from(&line[start..end])
}

#[cfg(all(test, target_os = "linux"))]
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
#[cfg(target_os = "linux")]
fn soname_is_the_short_name() {
    let lib = shared_library();
    assert!(lib.exists(), "missing {}", lib.display());
    let text = readelf_dynamic(&lib);
    assert!(
        text.contains("Library soname: [libricemath_xprec_fft_capi.so]"),
        "{text}"
    );
}

#[test]
#[cfg(target_os = "linux")]
fn program_linked_by_full_path_needs_short_name() {
    let lib = shared_library();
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
