"""Check the staged library contract without a build dependency."""

import importlib.util
import os
import runpy
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from types import ModuleType
from unittest.mock import MagicMock, patch
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = "pyrmathxprecfft"
SUFFIX = (
    ".dll"
    if sys.platform == "win32"
    else ".dylib"
    if sys.platform == "darwin"
    else ".so"
)
LIBRARY = (
    ("" if sys.platform == "win32" else "lib") + "ricemath_xprec_fft_capi" + SUFFIX
)


def backend(folder: Path) -> ModuleType:
    """Load the backend from a standalone copy of python/."""
    spec = importlib.util.spec_from_file_location(
        "contract_build", folder / "_build.py"
    )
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
            shutil.copytree(
                ROOT / "python", source, ignore=shutil.ignore_patterns("__pycache__")
            )
            staged = source / PACKAGE / "_lib"
            staged.mkdir(parents=True, exist_ok=True)
            content = b"staged platform library"
            (staged / LIBRARY).write_bytes(content)
            (staged / "other.dll").write_bytes(b"other platform")
            (source / PACKAGE / LIBRARY).write_bytes(b"legacy library")
            builder = backend(source)
            with (
                patch("shutil.which", return_value=None),
                patch("subprocess.run") as compile_call,
            ):
                filename = builder.build_wheel(str(Path(folder) / "wheels"))
            compile_call.assert_not_called()
            with ZipFile(Path(folder) / "wheels" / filename) as wheel:
                libraries = [
                    n
                    for n in wheel.namelist()
                    if Path(n).suffix in {".so", ".dylib", ".dll"}
                ]
                assert libraries == [f"{PACKAGE}/_lib/{LIBRARY}"]
                assert wheel.read(libraries[0]) == content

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
            shutil.copytree(
                ROOT / "python", source, ignore=shutil.ignore_patterns("__pycache__")
            )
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
            result = subprocess.run(
                [
                    "/python",
                    "-I",
                    "-c",
                    "import sys; from pathlib import Path; sys.path.insert(0, sys.argv[1]); "
                    "import pyrmathxprecfft as api; from pyrmathxprecfft import _native; "
                    "assert Path(api.__file__).is_relative_to(Path(sys.argv[1])); "
                    "assert Path(_native.LIB._name) == "
                    "Path(sys.argv[1]) / 'pyrmathxprecfft' / '_lib' / sys.argv[2]; "
                    "assert api.mul(2, 3) == [6, 0]",
                    str(installed),
                    LIBRARY,
                ],
                executable=sys.executable,
                cwd=installed,
                capture_output=True,
                text=True,
                timeout=20,
                check=False,
            )
            assert result.returncode == 0, result.stderr

    def test_build_frontend_uses_staged_library(self) -> None:
        """Given the build tool, when it builds offline, then it packs the staged file."""
        if importlib.util.find_spec("build") is None:
            self.skipTest("the optional Python build frontend is not installed")
        with tempfile.TemporaryDirectory() as folder:
            source = Path(folder) / "python"
            shutil.copytree(
                ROOT / "python", source, ignore=shutil.ignore_patterns("__pycache__")
            )
            staged = source / PACKAGE / "_lib"
            staged.mkdir(parents=True, exist_ok=True)
            content = b"staged platform library"
            (staged / LIBRARY).write_bytes(content)
            result = subprocess.run(
                ["/python", "-m", "build", "--wheel", "--no-isolation"],
                executable=sys.executable,
                cwd=source,
                env={**os.environ, "PATH": "", "PIP_NO_INDEX": "1"},
                capture_output=True,
                text=True,
                timeout=30,
                check=False,
            )
            assert result.returncode == 0, result.stdout + result.stderr
            wheels = list((source / "dist").glob("*.whl"))
            assert len(wheels) == 1
            with ZipFile(wheels[0]) as wheel:
                assert wheel.read(f"{PACKAGE}/_lib/{LIBRARY}") == content

    def test_no_tracked_build_output(self) -> None:
        """Given tracked paths, when checked, then none is a native build output."""
        result = subprocess.run(
            ["/git", "ls-files", "-z"],
            executable=shutil.which("git"),
            cwd=ROOT,
            capture_output=True,
            check=True,
            timeout=10,
        )
        for name in result.stdout.decode().split("\0"):
            path = Path(name)
            assert path.suffix not in {
                ".so",
                ".dylib",
                ".dll",
                ".whl",
                ".a",
                ".lib",
                ".o",
            }
            assert not {"target", "build", "dist", "__pycache__"}.intersection(
                path.parts
            ), name
