"""Private, typed layouts for the C interface."""

from __future__ import annotations

import ctypes as ct
import sys
from pathlib import Path

from ._number_forms import SIGNATURES


class Ratio(ct.Structure):
    """An exact ratio with signed 64-bit components."""

    num: int
    den: int
    _fields_ = [("num", ct.c_int64), ("den", ct.c_int64)]


class Double(ct.Structure):
    """A double-double value."""

    hi: float
    lo: float
    _fields_ = [("hi", ct.c_double), ("lo", ct.c_double)]


class Complex(ct.Structure):
    """A complex double-double value."""

    re: Double
    im: Double
    _fields_ = [("re", Double), ("im", Double)]


class Variance(ct.Structure):
    """Real and imaginary variances and their covariance."""

    re: float
    im: float
    cov: float
    _fields_ = [("re", ct.c_double), ("im", ct.c_double), ("cov", ct.c_double)]


class StdDev(ct.Structure):
    """Real and imaginary standard uncertainties."""

    re: float
    im: float
    _fields_ = [("re", ct.c_double), ("im", ct.c_double)]


class Detail(ct.Structure):
    """An error with its argument and rule."""

    kind: int
    name: bytes
    reason: bytes
    _fields_ = [("kind", ct.c_int32), ("name", ct.c_char * 32), ("reason", ct.c_char * 128)]


class Polar(ct.Structure):
    """Amplitude and phase standard uncertainties."""

    amplitude: float
    phase: float
    _fields_ = [("amplitude", ct.c_double), ("phase", ct.c_double)]


_SUFFIX = ".dll" if sys.platform == "win32" else ".dylib" if sys.platform == "darwin" else ".so"
_PREFIX = "" if sys.platform == "win32" else "lib"
LIBRARY_NAME = _PREFIX + "ricemath_xprec_fft_capi" + _SUFFIX
_LIBRARY = Path(__file__).parent / "_lib" / LIBRARY_NAME
if not _LIBRARY.is_file():
    _LIBRARY = Path(__file__).with_name(LIBRARY_NAME)
LIB = ct.CDLL(str(_LIBRARY))
D = ct.POINTER(Double)
C = ct.POINTER(Complex)
V = ct.POINTER(Variance)
S = ct.POINTER(StdDev)
F = ct.POINTER(ct.c_double)
Z = ct.c_size_t
INT = ct.c_int32

_SIGNATURES = {
    "new": [ct.c_double, ct.c_double, D],
    "from": [ct.c_double, D],
    "hi": [Double, F],
    "lo": [Double, F],
    "is_finite": [Double, ct.POINTER(INT)],
    "add": [Double, Double, D],
    "sub": [Double, Double, D],
    "mul": [Double, Double, D],
    "div": [Double, Double, D],
    "neg": [Double, D],
    "sqrt": [Double, D],
    "unit": [ct.c_uint64, ct.c_uint64, C],
    "fft_scratch_len": [Z, ct.POINTER(Z)],
    "convolve_scratch_len": [Z, Z, ct.POINTER(Z)],
    "czt_scratch_len": [Z, Z, ct.POINTER(Z)],
    "deconvolve_scratch_len": [Z, ct.POINTER(Z)],
    "fft": [C, Z, INT, C, Z, C, Z],
    "rfft": [D, Z, C, Z, C, Z],
    "irfft": [C, Z, D, Z, C, Z],
    "fft_u": [C, Z, INT, S, Z, C, Z, V, Z, C, Z],
    "rfft_u": [D, Z, S, Z, C, Z, V, Z, C, Z],
    "convolve": [D, Z, D, Z, D, Z, C, Z],
    "convolve_u": [D, Z, D, Z, F, Z, F, Z, D, Z, F, Z, C, Z],
    "czt": [C, Z, ct.c_double, ct.c_double, C, Z, C, Z],
    "czt_u": [C, Z, ct.c_double, ct.c_double, S, Z, C, Z, V, Z, C, Z],
    "deconvolve": [D, Z, D, Z, D, Z, C, Z, F],
    "deconvolve_u": [D, Z, D, Z, F, Z, D, Z, F, Z, C, Z, F],
    "amplitude_phase_uncertainty": [Complex, Variance, ct.POINTER(Polar)],
}
_FORM_TYPES = {
    "C": C, "D": D, "Z": Z, "ct.c_float": ct.c_float,
    "ct.POINTER(ct.c_float)": ct.POINTER(ct.c_float),
    "Ratio": Ratio, "ct.c_int64": ct.c_int64,
}
_SIGNATURES.update({name: [_FORM_TYPES[t] for t in args] for name, args in SIGNATURES.items()})
for _name, _args in _SIGNATURES.items():
    _function = getattr(LIB, "rm_xprecfft_" + _name)
    _function.argtypes = [*_args, ct.POINTER(Detail)]
    _function.restype = INT
