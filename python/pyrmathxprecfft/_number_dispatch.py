"""Checked scalar conversion without importing numpy."""

from __future__ import annotations

import math
import sys
from fractions import Fraction
from typing import SupportsFloat, TypeAlias

Phase: TypeAlias = int | float | Fraction | SupportsFloat


def _rounded(value: Phase, name: str) -> float:
    from . import XprecFftError

    try:
        result = float(value)
    except (OverflowError, ValueError) as error:
        raise XprecFftError("overflow", name, "the value does not fit f64") from error
    if isinstance(value, (int, Fraction)) and value != Fraction(result):
        if isinstance(value, int) or value.denominator == 1:
            raise XprecFftError("invalid_input", name, "the integer must fit f64 without rounding")
    return result


def phase_arguments(start: Phase, step: Phase, *, measured: bool) -> tuple[str, list[object]]:
    """Select a declared form, checking each scalar before C can convert it."""
    from . import XprecFftError, _native
    from ._number_forms import AVAILABLE

    values = (start, step)
    numpy = sys.modules.get("numpy")
    single = getattr(numpy, "float32", ())
    for name, value in zip(("start", "step"), values, strict=True):
        if isinstance(value, bool) or not isinstance(value, (int, float, Fraction, single)):
            raise XprecFftError("invalid_input", name, "must be float, int, Fraction or numpy.float32")
    if all(isinstance(value, single) for value in values):
        if "f32" not in AVAILABLE:
            raise XprecFftError("invalid_input", "start", "f32 form is not available")
        if not all(math.isfinite(float(value)) for value in values):
            raise XprecFftError("overflow", "start", "the value is outside the finite f32 range")
        return "" if measured else "_f32", [float(value) for value in values]
    rounded = [_rounded(value, name) for name, value in zip(("start", "step"), values, strict=True)]
    if measured or any(isinstance(value, (float, single)) for value in values):
        return "", rounded
    if "ratio" not in AVAILABLE:
        raise XprecFftError("invalid_input", "start", "ratio form is not available")
    ratios = [Fraction(value) for value in values]
    for name, value in zip(("start", "step"), ratios, strict=True):
        if not (-(1 << 63) <= value.numerator < 1 << 63 and 0 < value.denominator < 1 << 63):
            raise XprecFftError("overflow", name, "the ratio must fit signed 64-bit components")
    return "_ratio", [_native.Ratio(value.numerator, value.denominator) for value in ratios]
