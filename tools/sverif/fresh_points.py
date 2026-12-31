"""Write tests/sverif/generated/fresh_points.tsv: python3 -I tools/sverif/fresh_points.py.

The points are new: no input row equals an input row of tests/fixtures/values.tsv. The values come
from the oracle code of tools/oracle/gen_fixtures.py (mpmath, 80 digits); no value is typed by hand.
Option --upstream-src PATH names the upstream code of PROVENANCE.md (route X). PROVENANCE.md says
that no upstream code is ported, so the upstream column is `-` for each row.
Columns: function, args, error, value, scale, upstream (as the fixtures, plus the last column).
"""

import argparse
import datetime as dt
import importlib.util
import random
import sys
from pathlib import Path
from types import ModuleType

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
OUT_LENGTHS = ROOT / "tests" / "sverif" / "generated" / "fresh_fft_lengths.tsv"
# Lengths of D2.8 (1 to 64, 97, 128, 210, 1000) and of D2.20 (7, 11, 13, 97, 1009).
LENGTHS = sorted({*range(1, 65), 97, 128, 210, 1000, 7, 11, 13, 1009})
FIXTURES = ROOT / "tests" / "fixtures" / "values.tsv"


def load_oracle() -> ModuleType:
    """Import the oracle module without changing it."""
    path = ROOT / "tools" / "oracle" / "gen_fixtures.py"
    spec = importlib.util.spec_from_file_location("gen_fixtures", path)
    if spec is None or spec.loader is None:
        message = "cannot load tools/oracle/gen_fixtures.py"
        raise SystemExit(message)
    module = importlib.util.module_from_spec(spec)
    sys.modules["gen_fixtures"] = module
    spec.loader.exec_module(module)
    return module


G = load_oracle()
mp = G.mp


def rnd(count: int, seed: int, scale: float = 1) -> list:
    """Random double-double numbers of the size `scale`."""
    return [v * mp.mpf(scale) for v in G.randoms(count, seed)]


def arithmetic() -> None:
    """Points of add, sub, mul, div: main range, large, small, cancellation."""
    pairs = []
    a = rnd(3, 901)
    b = rnd(3, 902)
    pairs += [(G.split(x), G.split(y)) for x, y in zip(a, b, strict=True)]
    big = rnd(1, 903, mp.mpf(10) ** 200)[0]
    small = rnd(1, 904, mp.mpf(10) ** -200)[0]
    pairs.extend(
        (
            (G.split(big), G.split(rnd(1, 905)[0])),
            (G.split(small), G.split(rnd(1, 906)[0])),
        )
    )
    x = rnd(1, 907)[0]
    pairs.append((G.split(x), G.split(x + mp.mpf(2) ** -100)))
    for i, (x, y) in enumerate(zip(rnd(194, 908), rnd(194, 909), strict=True)):
        exponent = (i % 9 - 4) * 20
        pairs.append((G.split(x * mp.mpf(2) ** exponent), G.split(y)))
    for a, b in pairs:
        x, y = G.exact(a), G.exact(b)
        for name, v in (("add", x + y), ("sub", x - y), ("mul", x * y), ("div", x / y)):
            G.row(name, [[*a, *b]], G.split(v), scale=repr(abs(float(v))))


def roots() -> None:
    """Points of sqrt and of unit, near the edges of the reduction."""
    for v in (*rnd(97, 911), mp.mpf(2), mp.mpf(10) ** -200, mp.mpf(10) ** 200):
        w = abs(v)
        G.row("sqrt", [G.split(w)], G.split(mp.sqrt(G.exact(G.split(w)))), scale="1.0")
    pairs = [
        (5, 7),
        (11, 12),
        (12, 96),
        (13, 96),
        (11, 96),
        (333, 1000),
        (1, 2**33 + 1),
        (2**33, 2**34 + 1),
        (3, 2**64 - 1),
        (2**64 - 1, 2**64 - 3),
        (2**64 - 1, 7),
        (10, 6),
    ]
    state = 912
    for _ in range(188):
        state = (state * 6364136223846793005 + 1442695040888963407) % 2**64
        k = state
        state = (state * 6364136223846793005 + 1442695040888963407) % 2**64
        pairs.append((k, state or 1))
    for k, n in pairs:
        turn = 2 * mp.mpf(k) / n
        G.row(
            "unit",
            [k, n],
            G.split(mp.cospi(turn)) + G.split(mp.sinpi(turn)),
            scale="1.0",
        )


def transforms() -> None:
    """Points of dft and rfft at lengths that are not in the fixtures."""
    for n in (6, 9, 10, 13, 64):
        flat = rnd(2 * n, 920 + n)
        x = [
            mp.mpc(G.exact(G.split(a)), G.exact(G.split(b)))
            for a, b in zip(flat[::2], flat[1::2], strict=True)
        ]
        size = repr(float(mp.fsum(abs(v) for v in x)))
        for sign in (-1, 1):
            G.row("dft", [sign, G.parts(x)], G.parts(G.dft(x, sign)), scale=size)
        real = [v.real for v in x]
        half = G.dft([mp.mpc(v) for v in real], -1)[: n // 2 + 1]
        G.row(
            "rfft", [[p for v in real for p in G.split(v)]], G.parts(half), scale=size
        )


def fft_lengths() -> None:
    """Points of dft, forward and inverse, for each length of D2.8 and D2.20."""
    for n in LENGTHS:
        flat = rnd(2 * n, 2000 + n)
        x = [
            mp.mpc(G.exact(G.split(a)), G.exact(G.split(b)))
            for a, b in zip(flat[::2], flat[1::2], strict=True)
        ]
        size = repr(float(mp.fsum(abs(v) for v in x)))
        for sign in (-1, 1):
            G.row("dft", [sign, G.parts(x)], G.parts(G.dft(x, sign)), scale=size)


def products() -> None:
    """Points of convolve and czt."""
    for n, m in ((2, 2), (7, 3), (9, 24), (33, 5)):
        a = [G.exact(G.split(v)) for v in rnd(n, 940 + n)]
        b = [G.exact(G.split(v)) for v in rnd(m, 960 + m)]
        out = [
            mp.fsum(a[i] * b[k - i] for i in range(n) if 0 <= k - i < m)
            for k in range(n + m - 1)
        ]
        lists = [[p for v in x for p in G.split(v)] for x in (a, b)]
        size = repr(float(mp.fsum(abs(v) for v in a) * mp.fsum(abs(v) for v in b)))
        G.row("convolve", lists, [p for v in out for p in G.split(v)], scale=size)
    for n, start, step, count in (
        (6, 0.0, 0.1015625, 4),
        (9, 0.5, -0.0625, 5),
        (13, -0.375, 0.2109375, 3),
    ):
        x = [mp.mpc(G.exact(G.split(v))) for v in rnd(n, 980 + n)]
        out = [
            mp.fsum(
                v * mp.expjpi(-2 * j * (mp.mpf(start) + k * mp.mpf(step)))
                for j, v in enumerate(x)
            )
            for k in range(count)
        ]
        size = repr(float(mp.fsum(abs(v) for v in x)))
        G.row("czt", [start, step, count, G.parts(x)], G.parts(out), scale=size)


def unfolding() -> None:
    """Points of deconvolve: a wide Gaussian kernel."""
    for n, width in ((8, 1.2), (24, 2.0), (48, 2.7)):
        h = [
            mp.exp(-(mp.mpf(min(i, n - i)) ** 2) / (2 * mp.mpf(width) ** 2))
            for i in range(n)
        ]
        h = [G.exact(G.split(v)) for v in h]
        x = [mp.mpf(2 + (i in (1, 5)) * 3) for i in range(n)]
        y = [mp.fsum(h[(k - i) % n] * x[i] for i in range(n)) for k in range(n)]
        lists = [[p for v in q for p in G.split(v)] for q in (y, h)]
        gains = [abs(v) for v in G.dft([mp.mpc(v) for v in h], -1)]
        G.row(
            "deconvolve",
            lists,
            [float(v) for v in x],
            scale=repr(float(max(gains) / min(gains))),
        )


def main() -> None:
    """Make the points, check them against the fixtures, write the file."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--upstream-src", default=None)
    opts = parser.parse_args()
    random.seed(0)
    for group in (arithmetic, roots, transforms, products, unfolding):
        group()
    split_at = len(G.ROWS)
    fft_lengths()
    known = {
        tuple(line.split("\t")[:2]) for line in FIXTURES.read_text().splitlines()[2:]
    }
    rows = [r for r in G.ROWS if tuple(r.split("\t")[:2]) not in known]
    if len(rows) != len(G.ROWS):
        message = "a fresh point equals a fixture row"
        raise SystemExit(message)
    upstream = (
        "none" if opts.upstream_src is None else "none (no upstream function map)"
    )
    today = dt.datetime.now(tz=dt.UTC).date().isoformat()
    tool = "tools/sverif/fresh_points.py"
    head = f"# generator: {tool} {today} mpmath {mp.__version__} upstream {upstream}"
    columns = "function\targs\terror\tvalue\tscale\tupstream"
    for path, part in ((OUT, rows[:split_at]), (OUT_LENGTHS, rows[split_at:])):
        lines = [head, columns] + [r + "\t-" for r in part]
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
