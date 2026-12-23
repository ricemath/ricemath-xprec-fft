"""Run native calls against the installed wheel from the repository root."""

import importlib
import unittest
from pathlib import Path


class InstalledWheelTests(unittest.TestCase):
    """Check the copy installed by the shared workflow or staged by the gate."""

    def test_installed_native_calls(self) -> None:
        """Given an installed wheel, when called, then its own library gives exact results."""
        api = importlib.import_module("pyrmathxprecfft")
        native = importlib.import_module("pyrmathxprecfft._native")
        package = Path(api.__file__).resolve().parent
        source = Path(__file__).resolve().parents[1] / "pyrmathxprecfft"
        self.assertNotEqual(package, source)
        self.assertEqual(Path(native.LIB._name).resolve().parent, package / "_lib")
        self.assertEqual(api.mul(2, 3), [6, 0])
        self.assertEqual(api.convolve([1, 2], [3, 4]), [[3, 0], [10, 0], [8, 0]])
        self.assertEqual(api.irfft(api.rfft([1, 2, 3, 4]), 4), [[1, 0], [2, 0], [3, 0], [4, 0]])
