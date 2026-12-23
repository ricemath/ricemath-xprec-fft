"""Check the staged library contract without a build dependency."""

import importlib.util
import runpy
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import MagicMock, patch
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = "pyrmathxprecfft"
SUFFIX = ".dll" if sys.platform == "win32" else ".dylib" if sys.platform == "darwin" else ".so"
LIBRARY = ("" if sys.platform == "win32" else "lib") + "ricemath_xprec_fft_capi" + SUFFIX


def backend(folder: Path) -> object:
    """Load the backend from a standalone copy of python/."""
    spec = importlib.util.spec_from_file_location("contract_build", folder / "_build.py")
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class WheelContractTests(unittest.TestCase):
    """Prove the wheel contract with isolated package copies."""

    def test_staged_library_is_the_only_wheel_library(self) -> None:
        """Given staged libraries, when built, then only the platform file is packed."""
        with tempfile.TemporaryDirectory() as folder:
            source = Path(folder) / "python"
            shutil.copytree(ROOT / "python", source, ignore=shutil.ignore_patterns("__pycache__"))
            staged = source / PACKAGE / "_lib"
            staged.mkdir(parents=True, exist_ok=True)
            content = b"staged platform library"
            (staged / LIBRARY).write_bytes(content)
            (staged / "other.dll").write_bytes(b"other platform")
            (source / PACKAGE / LIBRARY).write_bytes(b"legacy library")
            builder = backend(source)
            with patch("shutil.which", return_value=None), patch("subprocess.run") as compile_call:
                filename = builder.build_wheel(str(Path(folder) / "wheels"))
            compile_call.assert_not_called()
            with ZipFile(Path(folder) / "wheels" / filename) as wheel:
                libraries = [n for n in wheel.namelist() if Path(n).suffix in {".so", ".dylib", ".dll"}]
                self.assertEqual(libraries, [f"{PACKAGE}/_lib/{LIBRARY}"])
                self.assertEqual(wheel.read(libraries[0]), content)

    def test_loader_prefers_staged_library_and_keeps_fallback(self) -> None:
        """Given both layouts, when loaded, then _lib wins and the old path still works."""
        with tempfile.TemporaryDirectory() as folder:
            source = Path(folder) / "_native.py"
            shutil.copyfile(ROOT / "python" / PACKAGE / "_native.py", source)
            staged = Path(folder) / "_lib" / LIBRARY
            staged.parent.mkdir()
            staged.touch()
            legacy = Path(folder) / LIBRARY
            legacy.touch()
            with patch("ctypes.CDLL", return_value=MagicMock()) as load:
                runpy.run_path(str(source))
            load.assert_called_once_with(str(staged))
            staged.unlink()
            with patch("ctypes.CDLL", return_value=MagicMock()) as load:
                runpy.run_path(str(source))
            load.assert_called_once_with(str(legacy))

    def test_unpacked_wheel_calls_its_own_library(self) -> None:
        """Given a staged C library, when unpacked alone, then a native call is correct."""
        library = ROOT / "target" / "release" / LIBRARY
        if not library.is_file():
            self.skipTest("the gate must build the C library before this check")
        with tempfile.TemporaryDirectory() as folder:
            source = Path(folder) / "python"
            shutil.copytree(ROOT / "python", source, ignore=shutil.ignore_patterns("__pycache__"))
            staged = source / PACKAGE / "_lib"
            staged.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(library, staged / LIBRARY)
            builder = backend(source)
            with patch("subprocess.run") as compile_call:
                filename = builder.build_wheel(str(Path(folder) / "wheels"))
            compile_call.assert_not_called()
            installed = Path(folder) / "installed"
            with ZipFile(Path(folder) / "wheels" / filename) as wheel:
                wheel.extractall(installed)
            code = (
                "import sys; from pathlib import Path; sys.path.insert(0, sys.argv[1]); "
                "import pyrmathxprecfft as api; from pyrmathxprecfft import _native; "
                "assert Path(api.__file__).is_relative_to(Path(sys.argv[1])); "
                "assert Path(_native.LIB._name) == "
                "Path(sys.argv[1]) / 'pyrmathxprecfft' / '_lib' / sys.argv[2]; "
                "assert api.mul(2, 3) == [6, 0]"
            )
            result = subprocess.run(
                ["/python", "-I", "-c", code, str(installed), LIBRARY],
                executable=sys.executable,
                cwd=installed,
                capture_output=True,
                text=True,
                timeout=20,
                check=False,
            )
            self.assertEqual(result.returncode, 0, result.stderr)

    def test_no_tracked_build_output(self) -> None:
        """Given tracked paths, when checked, then none is a native build output."""
        result = subprocess.run(
            ["git", "ls-files", "-z"], cwd=ROOT, capture_output=True, check=True, timeout=10,
        )
        for name in result.stdout.decode().split("\0"):
            path = Path(name)
            self.assertNotIn(path.suffix, {".so", ".dylib", ".dll", ".whl", ".a", ".lib", ".o"})
            self.assertFalse({"target", "build", "dist", "__pycache__"}.intersection(path.parts), name)
