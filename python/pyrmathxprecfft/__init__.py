"""Double-double transforms with hidden C storage and no runtime dependencies.

A real result is [hi, lo]. A complex result is [re_hi, re_lo, im_hi, im_lo].
Complex variances are [var_re, var_im, covariance], in squared sample units.
"""

from __future__ import annotations

import ctypes as ct
from collections.abc import Sequence
from fractions import Fraction
from typing import TypeAlias

from . import _native as _n

Real: TypeAlias = int | float | Fraction | Sequence[float]
Complex: TypeAlias = complex | Real
Standard: TypeAlias = float | Sequence[float]
ComplexStandard: TypeAlias = float | Sequence[float] | Sequence[Sequence[float]]
Values: TypeAlias = list[list[float]]
Transform: TypeAlias = Values | tuple[Values, Values]
RealTransform: TypeAlias = Values | tuple[Values, list[float]]
Deconvolved: TypeAlias = tuple[Values, float] | tuple[Values, float, list[float]]


class XprecFftError(ValueError):
    """A C or Python input error with kind, name and reason."""

    def __init__(self, kind: str, name: str, reason: str) -> None:
        """Store the C error fields and a readable message."""
        self.kind = kind
        self.name = name
        self.reason = reason
        super().__init__(f"{kind}: {name}: {reason}")


class XprecFftOverflowError(XprecFftError, OverflowError):
    """An integer or length that does not fit the C interface."""


def _call(name: str, *args: object) -> None:
    detail = _n.Detail()
    status = getattr(_n.LIB, "rm_xprecfft_" + name)(*args, ct.byref(detail))
    if status:
        kind = ("success", "invalid_input", "length", "overflow", "null_pointer", "internal")
        error = XprecFftOverflowError if status == 3 else XprecFftError
        raise error(kind[status], detail.name.decode(), detail.reason.decode())


def _integer(value: int, name: str, bits: int = ct.sizeof(ct.c_size_t) * 8) -> int:
    if not isinstance(value, int) or isinstance(value, bool) or value < 0:
        msg = "invalid_input"
        raise XprecFftError(msg, name, "must be a nonnegative integer")
    if value >= 1 << bits:
        msg = "overflow"
        raise XprecFftOverflowError(msg, name, "the value does not fit")
    return value


def _dd(value: Complex, name: str = "value") -> _n.Double:
    if isinstance(value, complex):
        if value.imag != 0.0:
            msg = "invalid_input"
            raise XprecFftError(msg, name, "must be real")
        value = value.real
    if isinstance(value, (int, float, Fraction)):
        hi = float(value)
        lo = float(value - Fraction(hi)) if isinstance(value, Fraction) else 0.0
        return _n.Double(hi, lo)
    if len(value) != 2:
        msg = "length"
        raise XprecFftError(msg, name, "a real value needs hi and lo")
    return _n.Double(*value)


def _cx(value: Complex, name: str = "value") -> _n.Complex:
    if isinstance(value, complex):
        return _n.Complex(_dd(value.real), _dd(value.imag))
    if isinstance(value, (int, float, Fraction)):
        return _n.Complex(_dd(value), _dd(0.0))
    if len(value) != 4:
        msg = "length"
        raise XprecFftError(msg, name, "a complex value needs four components")
    return _n.Complex(_n.Double(*value[:2]), _n.Double(*value[2:]))


def _real(value: _n.Double) -> list[float]:
    return [value.hi, value.lo]


def _complex(value: _n.Complex) -> list[float]:
    return [value.re.hi, value.re.lo, value.im.hi, value.im.lo]


def _std(value: ComplexStandard, *, real: bool = False) -> ct.Array[_n.StdDev]:
    if isinstance(value, (int, float)):
        pairs = [(float(value), 0.0 if real else float(value))]
    else:
        pairs = []
        for item in value:
            if isinstance(item, (int, float)):
                pairs.append((float(item), 0.0 if real else float(item)))
            elif len(item) == 2:
                pairs.append((float(item[0]), float(item[1])))
            else:
                msg = "length"
                raise XprecFftError(msg, "std_dev", "a complex uncertainty needs two values")
    return (_n.StdDev * len(pairs))(*(_n.StdDev(*pair) for pair in pairs))


def _standard(value: Standard) -> ct.Array[ct.c_double]:
    items = [value] if isinstance(value, (int, float)) else value
    return (ct.c_double * len(items))(*items)


def _length(name: str, *args: int) -> int:
    for index, value in enumerate(args):
        _integer(value, "n" if index == 0 else "m" if name == "convolve" else "count")
    out = ct.c_size_t()
    _call(name + "_scratch_len", *args, ct.byref(out))
    return out.value


def _transform(
    name: str,
    x: Sequence[Complex],
    shape: tuple[int, int],
    extra: Sequence[object],
    std_dev: ComplexStandard | None,
) -> Transform:
    count, work = shape
    real, inverse = name == "rfft", name == "irfft"
    source = (
        (_n.Double * len(x))(*(_dd(v, "x") for v in x))
        if real
        else (_n.Complex * len(x))(*(_cx(v, "x") for v in x))
    )
    output = (_n.Double * count)() if inverse else (_n.Complex * count)()
    scratch = (_n.Complex * work)()
    args: list[object] = [source, len(x), *extra]
    variance = (_n.Variance * count)()
    if std_dev is not None:
        sd = _std(std_dev, real=real)
        args.extend([sd, len(sd)])
    args.extend([output, count])
    if std_dev is not None:
        args.extend([variance, count])
    _call(name + ("_u" if std_dev is not None else ""), *args, scratch, work)
    values = [_real(v) if isinstance(v, _n.Double) else _complex(v) for v in output]
    if std_dev is None:
        return values
    return values, [[v.re, v.im, v.cov] for v in variance]


def fft(
    x: Sequence[Complex], direction: int = -1, std_dev: ComplexStandard | None = None
) -> Transform:
    """Transform samples; inverse (1) divides by n. Units are sample units.

    Invalid samples, direction or std_dev raise XprecFftError.
    Independent component errors give exact variances.
    >>> fft([1+0j, 0j])
    [[1.0, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0]]
    """
    if not isinstance(direction, int) or isinstance(direction, bool) or direction not in (-1, 1):
        msg = "invalid_input"
        raise XprecFftError(msg, "direction", "must be -1 or 1")
    return _transform("fft", x, (len(x), _length("fft", len(x))), [direction], std_dev)


def rfft(x: Sequence[Real], std_dev: ComplexStandard | None = None) -> Transform:
    """Transform real samples to n//2+1 bins in sample units.

    Invalid x or std_dev raises XprecFftError. Errors are independent.
    >>> rfft([1.0])
    [[1.0, 0.0, 0.0, 0.0]]
    """
    return _transform("rfft", x, (len(x) // 2 + 1, _length("fft", len(x))), [], std_dev)


def irfft(x: Sequence[Complex], n: int) -> Values:
    """Invert real spectrum x to n samples in sample units, with factor 1/n.

    Invalid x or n raises XprecFftError.
    >>> irfft([1+0j], 1)
    [[1.0, 0.0]]
    """
    _integer(n, "n")
    result = _transform("irfft", x, (n, _length("fft", n)), [], None)
    assert isinstance(result, list)
    return result


def czt(
    x: Sequence[Complex],
    start: float,
    step: float,
    count: int,
    std_dev: ComplexStandard | None = None,
) -> Transform:
    """Transform x at start+k*step turns per sample for count bins.

    Outputs have sample units. Independent errors give exact variances.
    Invalid x, start, step, count or std_dev raises XprecFftError.
    >>> czt([1+0j], 0.0, 0.25, 1)
    [[1.0, 0.0, 0.0, 0.0]]
    """
    return _transform("czt", x, (count, _length("czt", len(x), count)), [start, step], std_dev)


def convolve(
    a: Sequence[Real], b: Sequence[Real], std_dev: tuple[Standard, Standard] | None = None
) -> RealTransform:
    """Convolve a and b; units are the product of their sample units.

    std_dev is (std_dev_a, std_dev_b). Errors are independent. Variances use
    first derivatives. The returned real uncertainties are standard deviations.
    Invalid samples or uncertainties raise XprecFftError.
    >>> convolve([1.0], [2.0])
    [[2.0, 0.0]]
    """
    return _products("convolve", a, b, std_dev)


def deconvolve(
    y: Sequence[Real], h: Sequence[Real], std_dev: Standard | None = None
) -> Deconvolved:
    """Circularly deconvolve y by exact h; return (samples, spectral ratio).

    Sample units are y units divided by h units. With independent std_dev,
    append exact standard uncertainties. A singular h or invalid input raises
    XprecFftError.
    >>> deconvolve([2.0], [1.0])
    ([[2.0, 0.0]], 1.0)
    """
    return _deconvolve(y, h, std_dev)


def _products(
    name: str, a: Sequence[Real], b: Sequence[Real], std_dev: tuple[Standard, Standard] | None
) -> RealTransform:
    work = _length(name, len(a), len(b))
    count = max(0, len(a) + len(b) - 1)
    aa = (_n.Double * len(a))(*(_dd(v, "a") for v in a))
    bb = (_n.Double * len(b))(*(_dd(v, "b") for v in b))
    out = (_n.Double * count)()
    variance = (ct.c_double * count)()
    scratch = (_n.Complex * work)()
    args: list[object] = [aa, len(a), bb, len(b)]
    if std_dev is not None:
        if len(std_dev) != 2:
            msg = "length"
            raise XprecFftError(msg, "std_dev", "needs uncertainties for a and b")
        sa, sb = (_standard(v) for v in std_dev)
        args.extend([sa, len(sa), sb, len(sb)])
    args.extend([out, count])
    if std_dev is not None:
        args.extend([variance, count])
    _call(name + ("_u" if std_dev is not None else ""), *args, scratch, work)
    values = [_real(v) for v in out]
    if std_dev is None:
        return values
    return values, [v**0.5 for v in variance]


def _deconvolve(y: Sequence[Real], h: Sequence[Real], std_dev: Standard | None) -> Deconvolved:
    count = len(y)
    work = _length("deconvolve", count)
    yy = (_n.Double * count)(*(_dd(v, "y") for v in y))
    hh = (_n.Double * len(h))(*(_dd(v, "h") for v in h))
    out = (_n.Double * count)()
    variance = (ct.c_double * count)()
    scratch = (_n.Complex * work)()
    factor = ct.c_double()
    args: list[object] = [yy, count, hh, len(h)]
    if std_dev is not None:
        sd = _standard(std_dev)
        args.extend([sd, len(sd)])
    args.extend([out, count])
    if std_dev is not None:
        args.extend([variance, count])
    _call(
        "deconvolve" + ("_u" if std_dev is not None else ""), *args, scratch, work, ct.byref(factor)
    )
    values = [_real(v) for v in out]
    if std_dev is None:
        return values, factor.value
    return values, factor.value, [v**0.5 for v in variance]


def new(hi: float, lo: float) -> list[float]:
    """Form a real pair hi + lo in the input unit.

    Invalid inputs raise XprecFftError when the Rust rule rejects them.
    >>> new(1.0, 0.0)
    [1.0, 0.0]
    """
    out = _n.Double()
    _call("new", hi, lo, ct.byref(out))
    return _real(out)


def from_float(value: float) -> list[float]:
    """Convert a float in the input unit to a real pair.

    Invalid inputs raise XprecFftError when the Rust rule rejects them.
    >>> from_float(1.0)
    [1.0, 0.0]
    """
    out = _n.Double()
    _call("from", value, ct.byref(out))
    return _real(out)


def hi(value: Real) -> float:
    """Read the high part in the input unit.

    Invalid inputs raise XprecFftError when the Rust rule rejects them.
    >>> hi([1.0, 0.0])
    1.0
    """
    out = ct.c_double()
    _call("hi", _dd(value), ct.byref(out))
    return out.value


def lo(value: Real) -> float:
    """Read the low part in the input unit.

    Invalid inputs raise XprecFftError when the Rust rule rejects them.
    >>> lo([1.0, 0.0])
    0.0
    """
    out = ct.c_double()
    _call("lo", _dd(value), ct.byref(out))
    return out.value


def is_finite(value: Real) -> bool:
    """Test if a real pair is finite; this is dimensionless.

    Invalid inputs raise XprecFftError when the Rust rule rejects them.
    >>> is_finite(1.0)
    True
    """
    out = ct.c_int32()
    _call("is_finite", _dd(value), ct.byref(out))
    return bool(out.value)


def add(a: Real, b: Real) -> list[float]:
    """Add real pairs in their arithmetic units.

    Invalid inputs raise XprecFftError when the Rust rule rejects them.
    >>> add(1.0, 2.0)
    [3.0, 0.0]
    """
    out = _n.Double()
    _call("add", _dd(a, "a"), _dd(b, "b"), ct.byref(out))
    return _real(out)


def sub(a: Real, b: Real) -> list[float]:
    """Sub real pairs in their arithmetic units.

    Invalid inputs raise XprecFftError when the Rust rule rejects them.
    >>> sub(1.0, 2.0)
    [-1.0, 0.0]
    """
    out = _n.Double()
    _call("sub", _dd(a, "a"), _dd(b, "b"), ct.byref(out))
    return _real(out)


def mul(a: Real, b: Real) -> list[float]:
    """Mul real pairs in their arithmetic units.

    Invalid inputs raise XprecFftError when the Rust rule rejects them.
    >>> mul(1.0, 2.0)
    [2.0, 0.0]
    """
    out = _n.Double()
    _call("mul", _dd(a, "a"), _dd(b, "b"), ct.byref(out))
    return _real(out)


def div(a: Real, b: Real) -> list[float]:
    """Div real pairs in their arithmetic units.

    Invalid inputs raise XprecFftError when the Rust rule rejects them.
    >>> div(1.0, 2.0)
    [0.5, 0.0]
    """
    out = _n.Double()
    _call("div", _dd(a, "a"), _dd(b, "b"), ct.byref(out))
    return _real(out)


def neg(value: Real) -> list[float]:
    """Negate a real pair in its input unit.

    Invalid inputs raise XprecFftError when the Rust rule rejects them.
    >>> neg(1.0)
    [-1.0, -0.0]
    """
    out = _n.Double()
    _call("neg", _dd(value), ct.byref(out))
    return _real(out)


def sqrt(value: Real) -> list[float]:
    """Take the square root in square-root input units.

    Invalid inputs raise XprecFftError when the Rust rule rejects them.
    >>> sqrt(1.0)
    [1.0, 0.0]
    """
    out = _n.Double()
    _call("sqrt", _dd(value), ct.byref(out))
    return _real(out)


def unit(k: int, n: int) -> list[float]:
    """Return cosine and sine of 2*pi*k/n; k/n is in turns.

    Invalid inputs raise XprecFftError when the Rust rule rejects them.
    >>> unit(0, 1)
    [1.0, 0.0, 0.0, 0.0]
    """
    out = _n.Complex()
    _call("unit", _integer(k, "k", 64), _integer(n, "n", 64), ct.byref(out))
    return _complex(out)


def fft_scratch_len(n: int) -> int:
    """Return the C workspace count in complex elements.

    Invalid lengths raise XprecFftError or XprecFftOverflowError.
    >>> fft_scratch_len(1) > 0
    True
    """
    return _length("fft", n)


def convolve_scratch_len(n: int, m: int) -> int:
    """Return the C workspace count in complex elements.

    Invalid lengths raise XprecFftError or XprecFftOverflowError.
    >>> convolve_scratch_len(1, 1) > 0
    True
    """
    return _length("convolve", n, m)


def czt_scratch_len(n: int, count: int) -> int:
    """Return the C workspace count in complex elements.

    Invalid lengths raise XprecFftError or XprecFftOverflowError.
    >>> czt_scratch_len(1, 1) > 0
    True
    """
    return _length("czt", n, count)


def deconvolve_scratch_len(n: int) -> int:
    """Return the C workspace count in complex elements.

    Invalid lengths raise XprecFftError or XprecFftOverflowError.
    >>> deconvolve_scratch_len(1) > 0
    True
    """
    return _length("deconvolve", n)


def amplitude_phase_uncertainty(value: Complex, variance: Sequence[float]) -> list[float]:
    """Return amplitude uncertainty in sample units and phase uncertainty in radians.

    variance holds [var_re, var_im, covariance]. This uses first derivatives.
    Invalid covariance or a value zero within its uncertainty raises XprecFftError.
    >>> amplitude_phase_uncertainty(1+0j, [0.0, 0.0, 0.0])
    [0.0, 0.0]
    """
    if len(variance) != 3:
        msg = "length"
        raise XprecFftError(msg, "variance", "needs three components")
    out = _n.Polar()
    _call("amplitude_phase_uncertainty", _cx(value), _n.Variance(*variance), ct.byref(out))
    return [out.amplitude, out.phase]
