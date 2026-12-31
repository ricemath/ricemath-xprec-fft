"""Build a platform wheel with the C library, using only offline tools."""

from __future__ import annotations

import base64
import csv
import hashlib
import io
import os
import shutil
import subprocess
import sys
import sysconfig
import tarfile
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile

HERE = Path(__file__).resolve().parent
ROOT = HERE / "native" if (HERE / "native").is_dir() else HERE.parent
VERSION = next(
    line.split('"')[1]
    for line in (HERE / "pyproject.toml").read_text().splitlines()
    if line.startswith("version = ")
)
NAME = "pyrmathxprecfft"
INFO = f"{NAME}-{VERSION}.dist-info"
TAG = "py3-none-" + sysconfig.get_platform().replace("-", "_").replace(".", "_")
SUFFIX = ".dll" if sys.platform == "win32" else ".dylib" if sys.platform == "darwin" else ".so"
LIBRARY = ("" if sys.platform == "win32" else "lib") + "ricemath_xprec_fft_capi" + SUFFIX


def _metadata() -> dict[str, bytes]:
    return {
        "METADATA": (
            f"Metadata-Version: 2.1\nName: {NAME}\nVersion: {VERSION}\n"
            "Summary: Double-double transforms with uncertainties\n"
            "Requires-Python: >=3.10\nLicense: MIT OR Apache-2.0\n"
            "License-File: LICENSE-MIT\nLicense-File: LICENSE-APACHE\n"
            "Description-Content-Type: text/markdown\n\n" + (HERE / "README.md").read_text()
        ).encode(),
        "WHEEL": (
            f"Wheel-Version: 1.0\nGenerator: pyrmathxprecfft\nRoot-Is-Purelib: false\nTag: {TAG}\n"
        ).encode(),
        "LICENSE-MIT": (HERE / "LICENSE-MIT").read_bytes(),
        "LICENSE-APACHE": (HERE / "LICENSE-APACHE").read_bytes(),
    }


def prepare_metadata_for_build_wheel(
    metadata_directory: str, config_settings: dict[str, object] | None = None
) -> str:
    """Write metadata without loading or building the library."""
    del config_settings
    directory = Path(metadata_directory) / INFO
    directory.mkdir(parents=True, exist_ok=True)
    for name, data in _metadata().items():
        (directory / name).write_bytes(data)
    return INFO


def build_wheel(
    wheel_directory: str,
    config_settings: dict[str, object] | None = None,
    metadata_directory: str | None = None,
) -> str:
    """Pack a staged C library, or build it offline when no staged file exists."""
    del config_settings, metadata_directory
    library = HERE / NAME / "_lib" / LIBRARY
    if not library.is_file():
        cargo = shutil.which("cargo")
        if cargo is None:
            msg = "cargo is required when no C library is staged in _lib"
            raise RuntimeError(msg)
        # The resolved executable selects Cargo. argv[0] is a fixed label.
        subprocess.run(
            [
                "/cargo",
                "build",
                "--offline",
                "--locked",
                "-j",
                "2",
                "--release",
                "-p",
                "ricemath-xprec-fft-capi",
            ],
            executable=cargo,
            cwd=ROOT,
            check=True,
        )
        target = Path(os.environ.get("CARGO_TARGET_DIR", str(ROOT / "target")))
        if not target.is_absolute():
            target = ROOT / target
        library = target / "release" / LIBRARY
    entries = {
        f"{NAME}/{p.name}": p.read_bytes()
        for p in (HERE / NAME).iterdir()
        if p.suffix == ".py" or p.name in {"py.typed", "assistant.json"}
    }
    entries[f"{NAME}/_lib/{LIBRARY}"] = library.read_bytes()
    entries.update({f"{INFO}/{name}": data for name, data in _metadata().items()})
    records = io.StringIO(newline="")
    writer = csv.writer(records, lineterminator="\n")
    for name, data in sorted(entries.items()):
        digest = base64.urlsafe_b64encode(hashlib.sha256(data).digest()).rstrip(b"=").decode()
        writer.writerow([name, "sha256=" + digest, len(data)])
    writer.writerow([f"{INFO}/RECORD", "", ""])
    entries[f"{INFO}/RECORD"] = records.getvalue().encode()
    filename = f"{NAME}-{VERSION}-{TAG}.whl"
    Path(wheel_directory).mkdir(parents=True, exist_ok=True)
    with ZipFile(Path(wheel_directory) / filename, "w", ZIP_DEFLATED) as wheel:
        for name, data in sorted(entries.items()):
            wheel.writestr(name, data)
    return filename


def build_sdist(sdist_directory: str, config_settings: dict[str, object] | None = None) -> str:
    """Include the Python and Rust sources needed for an offline wheel build."""
    del config_settings
    stem = f"{NAME}-{VERSION}"
    filename = stem + ".tar.gz"
    Path(sdist_directory).mkdir(parents=True, exist_ok=True)
    with tarfile.open(Path(sdist_directory) / filename, "w:gz") as archive:
        for path in HERE.rglob("*"):
            if (
                "native" not in path.relative_to(HERE).parts
                and path.is_file()
                and (
                    path.suffix in {".py", ".toml", ".md", ".json"}
                    or path.name in {"py.typed", "LICENSE-MIT", "LICENSE-APACHE"}
                )
            ):
                archive.add(path, f"{stem}/{path.relative_to(HERE)}")
        for name in ("Cargo.toml", "Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE"):
            archive.add(ROOT / name, f"{stem}/native/{name}")
        for folder in ("src", "capi", "wasm"):
            for path in (ROOT / folder).rglob("*"):
                if path.is_file() and (path.suffix == ".rs" or path.name == "Cargo.toml"):
                    archive.add(path, f"{stem}/native/{path.relative_to(ROOT)}")
    return filename
