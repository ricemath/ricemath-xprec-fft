"""Checked scalar conversion without importing numpy."""

from __future__ import annotations

import ctypes as ct
import math
import sys
from fractions import Fraction
from typing import TYPE_CHECKING, SupportsFloat, TypeAlias

from ._errors import XprecFftError

if TYPE_CHECKING:
    from collections.abc import Sequence

Phase: TypeAlias = int | float | Fraction | SupportsFloat


class Ratio(ct.Structure):
    """An exact ratio with signed 64-bit components."""

    num: int
    den: int
    _fields_ = [("num", ct.c_int64), ("den", ct.c_int64)]


def _refused(name: str, reason: str) -> XprecFftError:
    return XprecFftError("invalid_input", name, reason)


def _rounded(value: Phase, name: str) -> float:
    try:
        result = float(value)
    except (OverflowError, ValueError) as error:
        raise _refused(name, "the value does not fit f64") from error
    if (
        isinstance(value, (int, Fraction))
        and (isinstance(value, int) or value.denominator == 1)
        and value != Fraction(result)
    ):
        raise _refused(name, "the integer must fit f64 without rounding")
    return result


def _ratio(value: Phase, name: str) -> Ratio:
    if not isinstance(value, (int, Fraction)):
        raise _refused(name, "the ratio form requires int or Fraction")
    ratio = Fraction(value)
    if not (-(1 << 63) <= ratio.numerator < 1 << 63 and 0 < ratio.denominator < 1 << 63):
        raise _refused(name, "the ratio must fit signed 64-bit components")
    return Ratio(ratio.numerator, ratio.denominator)


def select_phases(
    values: tuple[Phase, Phase], available: Sequence[str], *, measured: bool
) -> tuple[str, list[object]]:
    """Select a declared form, checking each scalar before C can convert it."""
    name = "start"
    numpy = sys.modules.get("numpy")
    candidate = getattr(numpy, "float32", None)
    single = candidate if isinstance(candidate, type) else type(None)
    for name, value in zip(("start", "step"), values, strict=True):
        if isinstance(value, bool) or not isinstance(value, (int, float, Fraction, single)):
            raise _refused(name, "must be float, int, Fraction or numpy.float32")
    if all(isinstance(value, single) for value in values):
        if "f32" not in available:
            raise _refused(name, "f32 form is not available")
        if not all(math.isfinite(float(value)) for value in values):
            raise _refused(name, "the value is outside the finite f32 range")
        return "" if measured else "_f32", [float(value) for value in values]
    rounded: list[object] = [
        _rounded(value, name) for name, value in zip(("start", "step"), values, strict=True)
    ]
    if measured or any(isinstance(value, (float, single)) for value in values):
        return "", rounded
    if "ratio" not in available:
        raise _refused(name, "ratio form is not available")
    ratios: list[object] = [
        _ratio(value, name) for name, value in zip(("start", "step"), values, strict=True)
    ]
    return "_ratio", ratios
