"""Compare fresh binding inputs with the exact Rust result bits."""

import importlib
import inspect
import json
import struct
import unittest
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def packed(value: object) -> str:
    """Flatten a numerical binding result and preserve signed zero bits."""
    if isinstance(value, (list, tuple)):
        return ",".join(packed(v) for v in value)
    if not isinstance(value, (int, float)):
        message = "expected a numeric binding result"
        raise TypeError(message)
    return struct.pack(">d", float(value)).hex()


def pairs(values: list[float], width: int) -> list[list[float]]:
    """Group the flat Rust components for the Python API."""
    return [values[i : i + width] for i in range(0, len(values), width)]


def invoke(api: object, name: str, args: list) -> object:
    """Call each public numerical function, including optional uncertainty forms."""
    base = name.removesuffix("_u")
    fn = getattr(api, base)
    if base in {"fft", "rfft", "irfft", "czt"}:
        args[0] = pairs(args[0], 2 if base == "rfft" else 4)
    elif base in {"convolve", "deconvolve"}:
        args[:2] = [pairs(v, 2) for v in args[:2]]
    if name.endswith("_u"):
        standard = args.pop()
        if base in {"fft", "czt"}:
            standard = pairs(standard, 2)
        return fn(*args, std_dev=standard)
    return fn(*args)


def fixture_inputs() -> set[str]:
    """Reject input tuples already present in the oracle fixtures."""
    rows = (ROOT / "tests/fixtures/values.tsv").read_text().splitlines()[2:]
    return {
        ",".join(
            sorted(
                packed(
                    [
                        float(v)
                        for v in line.split("\t")[1].replace(";", ",").replace("|", ",").split(",")
                    ]
                ).split(",")
            )
        )
        for line in rows
    }


class FreshBitsTests(unittest.TestCase):
    """The gate must exercise 50 distinct fresh points of every public function."""

    def test_fresh_public_function_bits(self) -> None:
        """Given fresh inputs, each Python value has the Rust value bits."""
        data = ROOT / "tests/sverif/generated/binding_points.jsonl"
        self.check_points(data.read_text().splitlines())

    def check_points(self, lines: list[str]) -> None:
        """Run actual binding calls and require a full set of distinct inputs."""
        api = importlib.import_module("pyrmathxprecfft")
        seen = defaultdict(set)
        fixtures = fixture_inputs()
        for line in lines:
            row = json.loads(line)
            name, args = row["function"], row["args"]
            fingerprint = ",".join(sorted(packed(args).split(",")))
            assert fingerprint not in fixtures, (name, "fixture input")
            signature = json.dumps(args)
            assert signature not in seen[name], (name, "duplicate input")
            seen[name].add(signature)
            assert packed(invoke(api, name, args)) == row["python_bits"], (name, signature)
        public = {
            name
            for name, fn in vars(api).items()
            if not name.startswith("_") and inspect.isfunction(fn) and fn.__module__ == api.__name__
        }
        assert set(seen) == public | {
            f"{n}_u" for n in ("fft", "rfft", "czt", "convolve", "deconvolve")
        }
        assert all(len(points) >= 50 for points in seen.values()), dict(seen)

    def test_short_function_fails(self) -> None:
        """Given only 49 points of one function, the binding check fails."""
        data = ROOT / "tests/sverif/generated/binding_points.jsonl"
        lines = data.read_text().splitlines()
        try:
            self.check_points(lines[1:])
        except AssertionError:
            return
        self.fail("49 fresh points were accepted")

    def test_changed_output_bit_fails(self) -> None:
        """Given a changed expected bit, the binding check fails."""
        data = ROOT / "tests/sverif/generated/binding_points.jsonl"
        lines = data.read_text().splitlines()
        row = json.loads(lines[0])
        row["python_bits"] = "0000000000000000,0000000000000000"
        lines[0] = json.dumps(row)
        try:
            self.check_points(lines)
        except AssertionError:
            return
        self.fail("changed result bits were accepted")
