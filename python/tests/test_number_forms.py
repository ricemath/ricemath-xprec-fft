"""Check generated numeric dispatch against the number-form register."""

import csv
import importlib
import inspect
import math
import struct
import subprocess
import sys
import unittest
from collections.abc import Iterator
from contextlib import contextmanager
from fractions import Fraction
from pathlib import Path
from unittest.mock import patch

import pyrmathxprecfft as api

ROOT = Path(__file__).resolve().parents[2]


@contextmanager
def expect_error(kind: type[Exception]) -> Iterator[None]:
    """Check errors with unittest and no third-party test dependency."""
    try:
        yield
    except kind:
        return
    message = f"expected {kind.__name__}"
    raise AssertionError(message)


class NumberFormsTests(unittest.TestCase):
    """Exercise each supported form and each documented binding gap."""

    def test_register_coverage(self) -> None:
        """Given the register, each form has dispatch or a reason on the page."""
        forms = importlib.import_module("pyrmathxprecfft._number_forms")
        page = (ROOT / "python/README.md").read_text()
        with (ROOT / "docs/number-forms.tsv").open() as stream:
            rows = list(csv.DictReader(stream, delimiter="\t"))
        for row in rows:
            function = getattr(api, row["function"])
            assert callable(function)
            if row["uncertain"] != "-":
                assert "std_dev" in inspect.signature(function).parameters
            for form in ("f32", "ratio", "integer"):
                if row[form] != "-":
                    key = f"{row['function']}:{form}"
                    assert key in forms.SUPPORTED or f"`{key}`" in page, key
        subprocess.run(
            [sys.executable, "-I", "tools/gen_python_number_forms.py", "--check"],
            cwd=ROOT,
            check=True,
        )

    def test_import_does_not_load_numpy(self) -> None:
        """Given a fresh interpreter, importing and using the package leaves numpy unloaded."""
        subprocess.run(
            [
                "/python", "-c",
                (
                    "import sys; import pyrmathxprecfft as p; "
                    "assert 'numpy' not in sys.modules; "
                    "p.czt([1+0j], 0, 1, 1); "
                    "assert 'numpy' not in sys.modules"
                ),
            ],
            executable=sys.executable,
            check=True,
        )

    def test_czt_register_example(self) -> None:
        """Given the listed two-sample example, all scalar forms keep plain bits."""
        x = [1 + 0j] * 2
        plain = api.czt(x, 0.125, 0.25, 2)
        with patch.object(api, "_call", wraps=vars(api)["_call"]) as calls:
            assert api.czt(x, Fraction(1, 8), Fraction(1, 4), 2) == plain
            assert calls.call_args_list[-1].args[0] == "czt_ratio"
        assert api.czt(x, 0, 1, 2) == api.czt(x, 0.0, 1.0, 2)
        assert api.czt(x, 0, 0.25, 2) == api.czt(x, 0.0, 0.25, 2)
        assert api.czt(x, Fraction(1, 8), 0.25, 2) == plain
        assert api.czt(x, Fraction(1, 8), Fraction(1, 4), 2, std_dev=0.0) == api.czt(
            x, 0.125, 0.25, 2, std_dev=0.0
        )

    def test_rounded_ratio_refuses_loss(self) -> None:
        """Given an integer that loses bits, rounded and mixed calls raise errors."""
        for value in (2**53 + 1, Fraction(2**53 + 1), 2**100 + 1):
            for step in (1, 0.25):
                with self.subTest(value=value, step=step), expect_error(api.XprecFftError):
                    api.czt([1 + 0j], value, step, 1)
        for value in (True, False):
            with expect_error(api.XprecFftError):
                api.czt([1 + 0j], value, 0.25, 1)
        with expect_error(ZeroDivisionError):
            api.czt([1 + 0j], Fraction(1, 0), 0, 1)

    def test_numpy_float32(self) -> None:
        """Given loaded numpy scalars, f32 dispatch uses C floats and rejects overflow."""
        try:
            numpy = importlib.import_module("numpy")
        except ModuleNotFoundError:
            self.skipTest("numpy is optional")
        x = [1 + 0j] * 2
        for start, step in ((0.125, 0.25), (0.1, 0.2)):
            a, b = numpy.float32(start), numpy.float32(step)
            with patch.object(api, "_call", wraps=vars(api)["_call"]) as calls:
                single = api.czt(x, a, b, 2)
                assert calls.call_args_list[-1].args[0] == "czt_f32"
            assert single == api.czt(x, float(a), float(b), 2)
            assert api.czt(x, a, b, 2, std_dev=0.0)[0] == single
        with numpy.errstate(over="ignore"):
            overflow = numpy.float32(1e40)
        assert math.isinf(float(overflow))
        with expect_error(api.XprecFftError):
            api.czt(x, overflow, numpy.float32(0), 2)
        for value in (True, 2**53 + 1):
            with expect_error(api.XprecFftError):
                api.czt(x, value, numpy.float32(0), 2)

    def test_plain_path_bits(self) -> None:
        """Given plain scalars, dispatch sends their original binary64 values."""
        forms = importlib.import_module("pyrmathxprecfft._number_forms")
        for a, b in ((0.1, 0.2), (-0.0, 0.25)):
            name, values = forms.phase_arguments(a, b, measured=False)
            assert name == ""
            assert struct.pack("dd", *values) == struct.pack("dd", a, b)
