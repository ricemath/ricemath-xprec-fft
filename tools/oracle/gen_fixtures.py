"""Write tests/fixtures/values.tsv and its MANIFEST: python3 -I tools/oracle/gen_fixtures.py.

The generator uses mpmath at 80 digits. Each number is two columns: hi and lo.
Columns: function, args, error, value, scale. Arguments are separated by a semicolon and list
items by a comma. No route calls the crate.
"""

import hashlib
import platform
import random
from pathlib import Path

import mpmath as mp

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "fixtures" / "values.tsv"
ROWS: list[str] = []


def text(value: object) -> str:
    """Give the text of an argument: a list becomes items with commas."""
    if isinstance(value, (list, tuple)):
        return ",".join(text(v) for v in value)
    if isinstance(value, float):
        return repr(value)
    return str(value)


def row(name: str, args: list[object], value: object, *, error: str = "", scale: str = "") -> None:
    """Add one fixture row."""
    joined = ";".join(text(a) for a in args)
    ROWS.append("\t".join([name, joined, error, text(value), scale]))


mp.mp.dps = 80


def split(v: mp.mpf) -> list[float]:
    """Give the two parts of the double-double number nearest to `v`."""
    hi = float(v)
    return [hi, float(v - mp.mpf(hi))]


def parts(values: list[mp.mpc]) -> list[float]:
    """Give re hi, re lo, im hi, im lo for each value."""
    return [p for v in values for q in (mp.re(v), mp.im(v)) for p in split(q)]


def randoms(count: int, seed: int) -> list[mp.mpf]:
    """Give random double-double numbers of size about 1."""
    chance = random.Random(seed)
    return [
        mp.mpf(chance.uniform(-1, 1)) + mp.mpf(chance.uniform(-1, 1)) * mp.mpf(2) ** -54
        for _ in range(count)
    ]


def exact(v: list[float]) -> mp.mpf:
    """Add the two parts."""
    return mp.mpf(v[0]) + mp.mpf(v[1])


def arithmetic() -> None:
    """Rows of the four operations: a hi, a lo, b hi, b lo; the result hi, lo."""
    pool = [split(v) for v in randoms(12, 1)] + [
        split(mp.pi),
        split(mp.mpf(1) / 3),
        [1e150, 1e130],
        [-3e-100, 0.0],
    ]
    pool += [split(mp.pi + mp.mpf(2) ** -90), [1.0, 0.0]]
    for i, a in enumerate(pool):
        for b in pool[i % 3 :: 3]:
            x, y = exact(a), exact(b)
            for name, v in (("add", x + y), ("sub", x - y), ("mul", x * y), ("div", x / y)):
                row(name, [[*a, *b]], split(v), scale=repr(abs(float(v))))


def roots() -> None:
    """Rows of sqrt (hi, lo) and of unit (k, n): cos and sin of 2 pi k / n."""
    for v in randoms(8, 2):
        row("sqrt", [split(abs(v))], split(mp.sqrt(exact(split(abs(v))))), scale="1.0")
    for n in (1, 3, 8, 100, 1021, 2**20):
        for k in sorted({0, 1 % n, n // 8, n // 4, n // 3, n // 2, n - 1}):
            turn = 2 * mp.mpf(k) / n
            row("unit", [k, n], split(mp.cospi(turn)) + split(mp.sinpi(turn)), scale="1.0")


def dft(x: list[mp.mpc], sign: int) -> list[mp.mpc]:
    """Sum the definition with 80 digits."""
    n = len(x)
    return [
        mp.fsum(v * mp.expjpi(mp.mpf(2 * sign * (j * k % n)) / n) for j, v in enumerate(x))
        for k in range(n)
    ]


def transforms() -> None:
    """Rows of dft (sign, samples) and rfft (samples); each number has the two parts hi, lo."""
    for n in (1, 2, 3, 4, 5, 7, 8, 11, 15, 16, 30, 37):
        flat = randoms(2 * n, 10 + n)
        x = [
            mp.mpc(exact(split(a)), exact(split(b)))
            for a, b in zip(flat[::2], flat[1::2], strict=True)
        ]
        size = repr(float(mp.fsum(abs(v) for v in x)))
        for sign in (-1, 1):
            row("dft", [sign, parts(x)], parts(dft(x, sign)), scale=size)
        real = [v.real for v in x]
        half = dft([mp.mpc(v) for v in real], -1)[: n // 2 + 1]
        row("rfft", [[p for v in real for p in split(v)]], parts(half), scale=size)


def products() -> None:
    """Rows of convolve (a, b), czt (start and step in cycles per sample, count, samples)."""
    for n, m in ((1, 1), (3, 5), (16, 16), (20, 7)):
        a = [exact(split(v)) for v in randoms(n, 40 + n)]
        b = [exact(split(v)) for v in randoms(m, 60 + m)]
        out = [
            mp.fsum(a[i] * b[k - i] for i in range(n) if 0 <= k - i < m) for k in range(n + m - 1)
        ]
        lists = [[p for v in x for p in split(v)] for x in (a, b)]
        size = repr(float(mp.fsum(abs(v) for v in a) * mp.fsum(abs(v) for v in b)))
        row("convolve", lists, [p for v in out for p in split(v)], scale=size)
    for n, start, step, count in ((5, 0.125, 0.03125, 9), (12, -0.25, 0.0078125, 6)):
        x = [mp.mpc(exact(split(v))) for v in randoms(n, 80 + n)]
        out = [
            mp.fsum(
                v * mp.expjpi(-2 * j * (mp.mpf(start) + k * mp.mpf(step))) for j, v in enumerate(x)
            )
            for k in range(count)
        ]
        size = repr(float(mp.fsum(abs(v) for v in x)))
        row("czt", [start, step, count, parts(x)], parts(out), scale=size)


def unfolding() -> None:
    """Rows of deconvolve: circular data y, kernel h; the x with h * x = y.

    The kernel is a wide Gaussian: the last one needs about 19 digits more than the data.
    """
    for n, width in ((16, 1.6), (32, 2.4), (64, 3.0)):
        h = [mp.exp(-(mp.mpf(min(i, n - i)) ** 2) / (2 * mp.mpf(width) ** 2)) for i in range(n)]
        h = [exact(split(v)) for v in h]
        x = [mp.mpf(1 + (i in (3, 4)) * 5) for i in range(n)]
        y = [mp.fsum(h[(k - i) % n] * x[i] for i in range(n)) for k in range(n)]
        lists = [[p for v in q for p in split(v)] for q in (y, h)]
        gains = [abs(v) for v in dft([mp.mpc(v) for v in h], -1)]
        size = repr(float(max(gains) / min(gains)))
        row("deconvolve", lists, [float(v) for v in x], scale=size)


GROUPS = (arithmetic, roots, transforms, products, unfolding)


def main() -> None:
    """Make every group of rows and write the two files."""
    for group in GROUPS:
        group()
    made_with = f"Python {platform.python_version()}, mpmath {mp.__version__}"
    head = [
        f"# generator: tools/oracle/gen_fixtures.py ({made_with})",
        "function\targs\terror\tvalue\tscale",
    ]
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join(head + ROWS) + "\n", encoding="utf-8")
    lines = ["# sha256, data rows, file"]
    for path, count in ((OUT, len(ROWS)), (Path(__file__).resolve(), 0)):
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        lines.append(f"{digest} {count} {path.relative_to(ROOT)}")
    (OUT.parent / "MANIFEST").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
