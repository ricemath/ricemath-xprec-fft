"""Write lib/pkgconfig/NAME.pc in the folder of a C archive. Usage: c_pkg_config.py FOLDER NAME."""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TEXT = """prefix=${{pcfiledir}}/../..
includedir=${{prefix}}/include
libdir=${{prefix}}/lib

Name: {name}
Description: C library of {package}
URL: https://ricemath.com/
Version: {version}
Cflags: -I${{includedir}}
Libs: -L${{libdir}} -l{name}
Libs.private: -lm -lpthread -ldl
"""


def main() -> None:
    """Write the file with the name and the version of capi/Cargo.toml."""
    folder, name = sys.argv[1:]
    cargo = (ROOT / "capi/Cargo.toml").read_text(encoding="utf-8")
    package, version = re.findall(r'^(?:name|version) = "([^"]+)"', cargo, re.MULTILINE)[:2]
    target = Path(folder) / "lib/pkgconfig"
    target.mkdir(parents=True, exist_ok=True)
    text = TEXT.format(name=name, package=package, version=version)
    (target / f"{name}.pc").write_text(text, encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
