"""Check that the assistant file is in the package and in the wheel."""

import importlib
import importlib.resources
import json
import sys
import tempfile
import unittest
from pathlib import Path
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parents[2]


class AssistantTests(unittest.TestCase):
    """Prove that the package carries docs/assistant/functions.json."""

    def test_package_has_the_file(self) -> None:
        """Given the package, when its resource is opened, then it equals the docs file."""
        resource = importlib.resources.files("pyrmathxprecfft").joinpath("assistant.json")
        text = resource.read_text("utf-8")
        assert text == (ROOT / "docs/assistant/functions.json").read_text("utf-8")
        assert json.loads(text)["library"] == "pyrmathxprecfft"

    def test_wheel_has_the_file(self) -> None:
        """Given a wheel, when it is opened, then it holds assistant.json."""
        sys.path.insert(0, str(ROOT / "python"))
        builder = importlib.import_module("_build")
        with tempfile.TemporaryDirectory() as folder:
            wheel = ZipFile(Path(folder) / builder.build_wheel(folder))
            with wheel:
                data = wheel.read("pyrmathxprecfft/assistant.json")
        assert data == (ROOT / "docs/assistant/functions.json").read_bytes()


if __name__ == "__main__":
    unittest.main()
