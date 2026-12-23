"""Check the metadata and the files of the NuGet package. Usage: dir version rid library."""

import re
import sys
import zipfile

d, version, rid, lib = sys.argv[1:5]
z = zipfile.ZipFile(f"{d}/RiceMath.XprecFft.{version}.nupkg")
names = z.namelist()
nuspec = z.read("RiceMath.XprecFft.nuspec").decode()
assert f"<version>{version}</version>" in nuspec, "version differs from Cargo.toml"
assert '<license type="expression">MIT OR Apache-2.0</license>' in nuspec, "licence"
assert "<readme>README.md</readme>" in nuspec and "README.md" in names, "readme"
assert re.search(r'<repository [^>]*url="https://github.com/ricemath/ricemath-xprec-fft"', nuspec), "repository"
assert "<dependency " not in nuspec, "the package has a dependency"
assert f"runtimes/{rid}/native/{lib}" in names, "native library"
assert "lib/net10.0/RiceMath.XprecFft.xml" in names, "XML documentation"
print("nupkg PASS")
