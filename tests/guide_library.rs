//! Guide staging must select the platform shared library among Cargo artifacts.

use std::path::Path;
use std::process::Command;

#[test]
fn guide_stages_the_platform_library_and_reports_a_missing_library() -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/check_guides.py").is_file() {
        assert!(!root.join(".git").exists(), "guide checker is missing");
        return Ok(());
    }
    let output = Command::new("python3")
        .args([
            "-I",
            "-c",
            r#"
import importlib.util
import pathlib
import sys
import tempfile
from unittest.mock import patch

spec = importlib.util.spec_from_file_location('guides', 'tools/check_guides.py')
guides = importlib.util.module_from_spec(spec)
spec.loader.exec_module(guides)
glob = pathlib.Path.glob
def artifacts(path, pattern):
    return iter(sorted(glob(path, pattern), key=lambda p: p.suffix != '.d'))
suffix = '.dll' if sys.platform == 'win32' else '.dylib' if sys.platform == 'darwin' else '.so'
prefix = '' if sys.platform == 'win32' else 'lib'
name = prefix + 'ricemath_xprec_fft_capi' + suffix
with tempfile.TemporaryDirectory() as folder:
    root = pathlib.Path(folder)
    release = root / 'target/release'
    release.mkdir(parents=True)
    source = root / 'python/pyrmathxprecfft'
    source.mkdir(parents=True)
    (source / '__init__.py').write_text('# package\n')
    # Cargo emits dependency, static, Rust and dynamic library files together.
    for other in ('.d', '.a', '.rlib', '.dll.a'):
        (release / ('libricemath_xprec_fft_capi' + other)).write_bytes(b'other artifact')
    library = release / name
    library.write_bytes(b'platform shared library')
    with (patch.object(guides, 'ROOT', root), patch.object(guides, 'run'),
          patch.object(pathlib.Path, 'glob', artifacts)):
        env = guides.python_env(root / 'staged')
        package = pathlib.Path(env['PYTHONPATH']) / 'pyrmathxprecfft'
        assert (package / '__init__.py').is_file()
        assert (package / '_lib' / name).read_bytes() == library.read_bytes()
        assert sorted(p.name for p in (package / '_lib').iterdir()) == [name]
        library.unlink()
        try:
            guides.python_env(root / 'missing')
        except FileNotFoundError as error:
            assert name in str(error), str(error)
        else:
            raise AssertionError('missing platform library was accepted')
"#,
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned());
    }
    Ok(())
}
