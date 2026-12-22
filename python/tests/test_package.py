"""Check the Python interface against Rust and the generated fixtures."""
import importlib
import inspect
from pathlib import Path
import re
import unittest

ROOT = Path(__file__).resolve().parents[2]


class PackageTests(unittest.TestCase):
    """Check the public package contract."""

    def test_coverage(self):
        """Given public Rust functions, each has a documented typed Python function."""
        api = importlib.import_module("pyrmathxprecfft")
        names = set()
        for path in (ROOT / "src").glob("*.rs"):
            names.update(re.findall(r"^\s*pub (?:const )?fn (\w+)", path.read_text(), re.M))
        names.update(["add", "sub", "mul", "div", "neg"])
        for rust in names:
            name = rust.removesuffix("_u")
            if name == "from":
                name = "from_float"
            fn = getattr(api, name)
            self.assertTrue(inspect.getdoc(fn), name)
            signature = inspect.signature(fn)
            self.assertNotEqual(signature.return_annotation, inspect.Signature.empty, name)
            for parameter in signature.parameters.values():
                self.assertNotEqual(parameter.annotation, inspect.Parameter.empty, name)


if __name__ == "__main__":
    unittest.main()
