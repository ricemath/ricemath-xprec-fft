"""Check the Python interface against Rust and the generated fixtures."""

import ctypes as ct
import doctest
import importlib
import inspect
import math
import os
import re
import struct
import subprocess
import sys
import tarfile
import tempfile
import unittest
from collections import defaultdict
from collections.abc import Callable
from concurrent.futures import ThreadPoolExecutor
from fractions import Fraction
from itertools import chain
from pathlib import Path
from zipfile import ZipFile

from pyrmathxprecfft import XprecFftError

ROOT = Path(__file__).resolve().parents[2]


class PackageTests(unittest.TestCase):
    """Check the public package contract."""

    def test_coverage(self) -> None:
        """Given public Rust functions, each has a documented typed Python function."""
        api = importlib.import_module("pyrmathxprecfft")
        names = set()
        for path in (ROOT / "src").glob("*.rs"):
            names.update(
                re.findall(
                    r"^\s*pub (?:const )?fn (\w+)", path.read_text(), re.MULTILINE
                )
            )
        names.update(["add", "sub", "mul", "div", "neg"])
        for rust in names:
            name = rust.removesuffix("_u")
            if name == "from":
                name = "from_float"
            fn = getattr(api, name)
            assert inspect.getdoc(fn), name
            signature = inspect.signature(fn)
            assert signature.return_annotation is not inspect.Signature.empty, name
            for parameter in signature.parameters.values():
                assert parameter.annotation is not inspect.Parameter.empty, name

    def test_native_signatures(self) -> None:
        """Given the C API, calls use typed arguments and integer status results."""
        native = importlib.import_module("pyrmathxprecfft._native")
        for function in (native.LIB.rm_xprecfft_new, native.LIB.rm_xprecfft_fft):
            assert function.argtypes[-1] == ct.POINTER(native.Detail)
            assert function.restype is ct.c_int32

    def test_fixtures_and_threads(self) -> None:
        """Given fixture inputs, four threads get identical Rust result bits."""
        reference = read_reference()
        with ThreadPoolExecutor(max_workers=4) as pool:
            results = list(pool.map(replay, [reference] * 4))
        assert min(results) >= 40

    def test_uncertainty(self) -> None:
        """Given std_dev, all five transforms match the Rust reference bits."""
        api = importlib.import_module("pyrmathxprecfft")
        reference = read_reference()
        for n, one in ((6, False), (5, False), (4, True)):
            x = [complex(sample(i, 0), sample(i, 1)) for i in range(n)]
            std = [[0.125, 0.25]] if one else [[sd(i), sd(i + 3)] for i in range(n)]
            for d, direction in enumerate((-1, 1)):
                value, variance = api.fft(x, direction, std_dev=std)
                assert (
                    bits(flat(value) + flat(variance)) == reference["fft_u", n * 10 + d]
                )
                assert bits(flat(value)) == bits(flat(api.fft(x, direction)))
            real = [sample(i, 2) for i in range(n)]
            value, variance = api.rfft(
                real, std_dev=0.125 if one else [sd(i) for i in range(n)]
            )
            assert bits(flat(value) + flat(variance)) == reference["rfft_u", n]
            value, variance = api.czt(x, 0.125, 0.0625, 7, std_dev=std)
            assert bits(flat(value) + flat(variance)) == reference["czt_u", n]
            for call in (
                lambda x=x: api.fft(x, std_dev=[[-1, 0]]),
                lambda real=real: api.rfft(real, std_dev=[float("nan")]),
                lambda x=x: api.czt(x, 0, 0.25, 7, std_dev=[[float("inf"), 0]]),
            ):
                expect_error(call, "std_dev")
            value, variance = api.fft(x, std_dev=0.0)
            assert bits(flat(value)) == bits(flat(api.fft(x)))
            assert all(v == 0 for v in flat(variance))
        a = [sample(i, 3) for i in range(5)]
        b = [sample(i, 4) for i in range(3)]
        value, standard = api.convolve(
            a, b, std_dev=([sd(i) for i in range(5)], 0.0625)
        )
        expected = floats(reference["convolve_u", 0])
        assert bits(flat(value)) == bits(expected[:14])
        assert bits(standard) == bits([v**0.5 for v in expected[14:]])
        assert bits(flat(value)) == bits(flat(api.convolve(a, b)))
        y = [sample(i, 5) for i in range(6)]
        h = [4, 1, 0, 0, 0, 1]
        value, factor, standard = api.deconvolve(
            y, h, std_dev=[sd(i) for i in range(6)]
        )
        expected = floats(reference["deconvolve_u", 0])
        assert bits(flat(value)) == bits(expected[:12])
        assert bits(standard) == bits([v**0.5 for v in expected[12:18]])
        assert bits([factor]) == bits(expected[18:])
        expect_error(lambda: api.deconvolve(y, h, std_dev=-1), "std_dev")
        expect_error(lambda: api.convolve(a, b, std_dev=([-1], 0)), "std_dev_a")
        expect_error(lambda: api.convolve(a, b, std_dev=(0, [-1])), "std_dev_b")
        for result in (
            api.convolve(a, b, std_dev=(0, 0))[1],
            api.deconvolve(y, h, std_dev=0)[2],
        ):
            assert all(v == 0 for v in result)

    def test_scalar_fixtures(self) -> None:
        """Given scalar fixtures, results meet the Rust fixture error bounds."""
        api = importlib.import_module("pyrmathxprecfft")
        checked = 0
        for line in (ROOT / "tests/fixtures/values.tsv").read_text().splitlines()[2:]:
            name, args, _, expected, scale = line.split("\t")
            if name not in {"add", "sub", "mul", "div", "sqrt", "unit"}:
                continue
            if name == "unit":
                k, n = map(int, args.split(";"))
                value = api.unit(k, n)
            else:
                parts = [float(v) for v in args.split(",")]
                value = (
                    api.sqrt(parts)
                    if name == "sqrt"
                    else getattr(api, name)(parts[:2], parts[2:])
                )
            want = [float(v) for v in expected.split(",")]
            limit = Fraction(float(scale)) * Fraction(1, 2**100)
            for i in range(0, len(want), 2):
                gap = Fraction(value[i]) + Fraction(value[i + 1])
                gap -= Fraction(want[i]) + Fraction(want[i + 1])
                assert abs(gap) <= limit, (name, args)
            checked += 1
        assert checked >= 470

    def test_uncertainty_direct_sum_and_monte_carlo(self) -> None:
        """Given independent errors, direct sums and seeded samples verify propagation."""
        api = importlib.import_module("pyrmathxprecfft")
        n = 7
        standard = [[sd(i), sd(i + 3)] for i in range(n)]
        _, variances = api.fft([0j] * n, std_dev=standard)
        for k, variance in enumerate(variances):
            re = im = cov = 0.0
            for j, (sr, si) in enumerate(standard):
                angle = -2 * math.pi * j * k / n
                c, s = math.cos(angle), math.sin(angle)
                re += c * c * sr * sr + s * s * si * si
                im += s * s * sr * sr + c * c * si * si
                cov += c * s * (sr * sr - si * si)
            for got, want in zip(variance, [re, im, cov], strict=True):
                assert abs(got - want) < 1e-14
        seed = 713
        _, predicted = api.convolve([2.0], [3.0], std_dev=(0.001, 0.002))
        polar = api.amplitude_phase_uncertainty(3 + 4j, [1e-6, 4e-6, 0])
        products, amplitudes, phases = [], [], []
        for _ in range(8000):
            # A fixed integer seed makes this Monte Carlo check repeatable.
            seed = (1664525 * seed + 1013904223) % 2**32
            u = (seed + 0.5) / 2**32
            seed = (1664525 * seed + 1013904223) % 2**32
            angle = 2 * math.pi * (seed + 0.5) / 2**32
            radius = math.sqrt(-2 * math.log(u))
            a = radius * math.cos(angle) * 0.001
            b = radius * math.sin(angle) * 0.002
            products.append((2 + a) * (3 + b))
            amplitudes.append(math.hypot(3 + a, 4 + b))
            phases.append(math.atan2(4 + b, 3 + a))
        for values, expected in zip(
            [products, amplitudes, phases], [predicted[0], *polar], strict=True
        ):
            mean = sum(values) / len(values)
            observed = (sum((v - mean) ** 2 for v in values) / len(values)) ** 0.5
            assert abs(observed / expected - 1) < 0.04

    def test_errors_and_examples(self) -> None:
        """Given rejected inputs, exceptions expose kind, name and reason."""
        api = importlib.import_module("pyrmathxprecfft")
        for call, name in (
            (lambda: api.fft([complex(float("nan"), 0)]), "x"),
            (lambda: api.fft([1j], direction=3), "direction"),
            (lambda: api.unit(0, 0), "n"),
            (lambda: api.fft([[1, 2, 3]]), "x"),
            (lambda: api.amplitude_phase_uncertainty(0j, [1, 1, 0]), "value"),
        ):
            expect_error(call, name)
        for n in (-1, 2**100):
            expect_error(lambda n=n: api.fft_scratch_len(n), "n")
        error = expect_error(lambda: api.unit(2**64, 1), "k")
        assert isinstance(error, OverflowError)
        assert error.kind == "overflow"
        assert api.mul(2, 3) == [6, 0]
        assert api.div(3, 2) == [1.5, 0]
        assert api.neg(-2) == [2, 0]
        for call in (
            lambda: api.convolve_scratch_len(-1, 1),
            lambda: api.czt_scratch_len(-1, 1),
            lambda: api.deconvolve_scratch_len(-1),
        ):
            expect_error(call, "n")
        assert api.new(1, 0) == [1, 0]
        assert api.from_float(1) == [1, 0]
        assert api.hi(1) == 1
        assert api.lo(1) == 0
        assert api.is_finite(float("inf")) is False
        assert api.sub(api.add(Fraction(1, 1) + Fraction(1, 2**80), -1), 0)[0] == 2**-80
        for n in (1, 2, 5, 6, 8):
            x = list(range(n))
            restored = api.irfft(api.rfft(x), n)
            assert all(
                abs(hi + lo - v) < 1e-28
                for (hi, lo), v in zip(restored, x, strict=False)
            )
        assert doctest.testmod(api, verbose=False).failed == 0

    def test_sdist(self) -> None:
        """Given a source archive, it holds the Rust library and C wrapper sources."""
        sys.path.insert(0, str(ROOT / "python"))
        builder = importlib.import_module("_build")
        with tempfile.TemporaryDirectory() as folder:
            with tarfile.open(Path(folder) / builder.build_sdist(folder)) as archive:
                members = set(archive.getnames())
            stem = f"{builder.NAME}-{builder.VERSION}"
            for source in ("Cargo.toml", "capi/Cargo.toml", "src/lib.rs"):
                assert f"{stem}/native/{source}" in members

    def test_wheel(self) -> None:
        """Given an offline wheel, its own C library works after extraction."""
        sys.path.insert(0, str(ROOT / "python"))
        builder = importlib.import_module("_build")
        project = (ROOT / "python/pyproject.toml").read_text()
        assert f'version = "{builder.VERSION}"' in project
        assert 'requires-python = ">=3.10"' in project
        assert "dependencies = []" in project
        for licence in ("LICENSE-MIT", "LICENSE-APACHE"):
            assert (ROOT / "python" / licence).read_bytes() == (
                ROOT / licence
            ).read_bytes()
        with tempfile.TemporaryDirectory() as folder:
            metadata = Path(folder) / builder.prepare_metadata_for_build_wheel(folder)
            filename = builder.build_wheel(folder)
            with ZipFile(Path(folder) / filename) as wheel:
                for entry in metadata.iterdir():
                    assert (
                        wheel.read(builder.INFO + "/" + entry.name)
                        == entry.read_bytes()
                    )
                assert "pyrmathxprecfft/py.typed" in wheel.namelist()
                assert any(name.endswith(builder.LIBRARY) for name in wheel.namelist())
                assert (
                    wheel.read(builder.INFO + "/WHEEL")
                    .decode()
                    .endswith(builder.TAG + "\n")
                )
                for member in wheel.namelist():
                    wheel.extract(member, folder)
            # Load the installed package in isolation, without a source-tree library.
            result = subprocess.run(
                [
                    "/python",
                    "-I",
                    "-c",
                    (
                        'import sys; sys.path.insert(0, "."); '
                        "import pyrmathxprecfft as p; assert p.convolve([1], [2]) == [[2, 0]]"
                    ),
                ],
                cwd=folder,
                executable=sys.executable,
                check=False,
                capture_output=True,
                text=True,
            )
            assert result.returncode == 0, result.stderr


def read_reference() -> dict[tuple[str, int], str]:
    """Read indexed results from the Rust reference program."""
    return {
        (name, int(index)): value
        for name, index, value in (
            line.split("\t")
            for line in Path(
                os.environ.get(
                    "RICEMATH_XPREC_FFT_REPLAY_RESULTS",
                    str(ROOT / "target/python-reference.txt"),
                )
            )
            .read_text()
            .splitlines()
        )
    }


def bits(values: list[float]) -> str:
    """Encode values as the reference program does."""
    return ",".join(struct.pack(">d", value).hex() for value in values)


def floats(value: str) -> list[float]:
    """Decode the Rust bit patterns without rounding."""
    return [struct.unpack(">d", bytes.fromhex(part))[0] for part in value.split(",")]


def flat(values: list[list[float]]) -> list[float]:
    """Flatten ordinary Python results for bit comparison."""
    return list(chain.from_iterable(values))


def sample(i: int, k: int) -> float:
    """Use the same generated sample formula as Rust."""
    return ((i * 37 + k * 11 + 5) % 17) / 8 - 1


def sd(i: int) -> float:
    """Use the same standard uncertainties as Rust."""
    return ((i * 5 + 3) % 7) / 16


def expect_error(call: Callable[[], object], name: str) -> XprecFftError:
    """Check that a rejected input retains the argument and the rule."""
    try:
        call()
    except XprecFftError as error:
        caught = error
    else:
        raise AssertionError(name)
    assert isinstance(caught, ValueError)
    assert caught.kind
    assert caught.name == name
    assert caught.reason
    return caught


def replay(reference: dict[tuple[str, int], str]) -> int:
    """Replay each transform fixture and compare every output bit to Rust."""
    api = importlib.import_module("pyrmathxprecfft")
    counter = defaultdict(int)
    for line in (ROOT / "tests/fixtures/values.tsv").read_text().splitlines()[2:]:
        name, arguments, _, _, _ = line.split("\t")
        args = arguments.split(";")

        def nums(text: str, width: int) -> list[list[float]]:
            values = [float(v) for v in text.split(",")]
            return [values[i : i + width] for i in range(0, len(values), width)]

        if name == "dft":
            result = api.fft(nums(args[1], 4), int(args[0]))
        elif name == "rfft":
            result = api.rfft(nums(args[0], 2))
        elif name == "convolve":
            result = api.convolve(nums(args[0], 2), nums(args[1], 2))
        elif name == "czt":
            result = api.czt(
                nums(args[3], 4), float(args[0]), float(args[1]), int(args[2])
            )
        elif name == "deconvolve":
            result, factor = api.deconvolve(nums(args[0], 2), nums(args[1], 2))
            result = [*result, [factor]]
        else:
            continue
        assert bits(flat(result)) == reference[name, counter[name]], (
            name,
            counter[name],
        )
        counter[name] += 1
    return sum(counter.values())


if __name__ == "__main__":
    unittest.main()
