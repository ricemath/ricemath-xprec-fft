/* The boundary copies R numeric arrays into the C header's value types. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <limits.h>
#include <math.h>
#include <stdint.h>
#include <string.h>
#include "ricemath_xprec_fft.h"

static void check(int32_t status, const rm_xprecfft_detail *detail) {
    if (status != 0)
        Rf_error("status %d: %s: %s", (int)status,
                 (const char *)detail->name, (const char *)detail->reason);
}
static SEXP arg(SEXP args, R_xlen_t i, R_xlen_t multiple) {
    if (i >= XLENGTH(args)) Rf_error("arguments: missing input");
    SEXP x = VECTOR_ELT(args, i);
    if (TYPEOF(x) != REALSXP || XLENGTH(x) % multiple != 0)
        Rf_error("arguments: invalid numeric array");
    return x;
}
static double scalar(SEXP args, R_xlen_t i) {
    SEXP x = arg(args, i, 1);
    if (XLENGTH(x) != 1) Rf_error("arguments: expected one number");
    return REAL(x)[0];
}
static size_t count(SEXP args, R_xlen_t i) {
    double x = scalar(args, i);
    if (!R_FINITE(x) || x < 0 || x != floor(x) || x > INT_MAX / 16)
        Rf_error("count: outside the R buffer limit");
    return (size_t)x;
}
static rm_xprecfft_double dd(SEXP args, R_xlen_t i) {
    SEXP x = arg(args, i, 2);
    if (XLENGTH(x) != 2) Rf_error("value: needs hi and lo");
    rm_xprecfft_double out = {REAL(x)[0], REAL(x)[1]};
    return out;
}
static rm_xprecfft_double *reals(SEXP x) {
    size_t n = (size_t)XLENGTH(x) / 2;
    rm_xprecfft_double *out = (rm_xprecfft_double *)R_alloc(n ? n : 1, sizeof(*out));
    for (size_t i = 0; i < n; ++i) {
        out[i].hi = REAL(x)[2*i]; out[i].lo = REAL(x)[2*i+1];
    }
    return out;
}
static rm_xprecfft_complex *complexes(SEXP x) {
    size_t n = (size_t)XLENGTH(x) / 4;
    rm_xprecfft_complex *out = (rm_xprecfft_complex *)R_alloc(n ? n : 1, sizeof(*out));
    for (size_t i = 0; i < n; ++i) {
        out[i].re.hi = REAL(x)[4*i]; out[i].re.lo = REAL(x)[4*i+1];
        out[i].im.hi = REAL(x)[4*i+2]; out[i].im.lo = REAL(x)[4*i+3];
    }
    return out;
}
static SEXP real_result(const rm_xprecfft_double *x, size_t n) {
    SEXP out = Rf_allocVector(REALSXP, (R_xlen_t)(2*n));
    for (size_t i = 0; i < n; ++i) {
        REAL(out)[2*i] = x[i].hi; REAL(out)[2*i+1] = x[i].lo;
    }
    return out;
}
static SEXP complex_result(const rm_xprecfft_complex *x, size_t n) {
    SEXP out = Rf_allocVector(REALSXP, (R_xlen_t)(4*n));
    for (size_t i = 0; i < n; ++i) {
        REAL(out)[4*i] = x[i].re.hi; REAL(out)[4*i+1] = x[i].re.lo;
        REAL(out)[4*i+2] = x[i].im.hi; REAL(out)[4*i+3] = x[i].im.lo;
    }
    return out;
}
static SEXP transform(const char *op, SEXP args) {
    int real = strcmp(op, "rfft") == 0, inverse = strcmp(op, "irfft") == 0;
    int chirp = strcmp(op, "czt") == 0, uncertain = scalar(args, 4) != 0;
    SEXP x = arg(args, 0, real ? 2 : 4), sd = arg(args, 3, 2);
    size_t n = (size_t)XLENGTH(x) / (real ? 2u : 4u), m = count(args, 1), work = 0;
    rm_xprecfft_detail detail = {0};
    check(chirp ? rm_xprecfft_czt_scratch_len(n, m, &work, &detail)
                : rm_xprecfft_fft_scratch_len(inverse ? m : n, &work, &detail), &detail);
    rm_xprecfft_complex *scratch = (rm_xprecfft_complex *)R_alloc(work ? work : 1, sizeof(*scratch));
    rm_xprecfft_complex *out = (rm_xprecfft_complex *)R_alloc(m ? m : 1, sizeof(*out));
    rm_xprecfft_double *rout = (rm_xprecfft_double *)R_alloc(m ? m : 1, sizeof(*rout));
    rm_xprecfft_variance *variance = (rm_xprecfft_variance *)R_alloc(m ? m : 1, sizeof(*variance));
    size_t ns = (size_t)XLENGTH(sd) / 2;
    rm_xprecfft_std_dev *s = (rm_xprecfft_std_dev *)R_alloc(ns ? ns : 1, sizeof(*s));
    for (size_t i = 0; i < ns; ++i) {
        s[i].re = REAL(sd)[2*i]; s[i].im = REAL(sd)[2*i+1];
    }
    int32_t status;
    if (real) {
        rm_xprecfft_double *input = reals(x);
        status = uncertain ? rm_xprecfft_rfft_u(input,n,s,ns,out,m,variance,m,scratch,work,&detail)
                           : rm_xprecfft_rfft(input,n,out,m,scratch,work,&detail);
    } else {
        rm_xprecfft_complex *input = complexes(x);
        if (inverse) status = rm_xprecfft_irfft(input,n,rout,m,scratch,work,&detail);
        else if (chirp) {
            SEXP extra = arg(args, 2, 2);
            if (XLENGTH(extra) != 2) Rf_error("frequencies: need start and step");
            double start = REAL(extra)[0], step = REAL(extra)[1];
            status = uncertain ? rm_xprecfft_czt_u(input,n,start,step,s,ns,out,m,variance,m,scratch,work,&detail)
                               : rm_xprecfft_czt(input,n,start,step,out,m,scratch,work,&detail);
        } else {
            double direction = scalar(args, 2);
            if (direction != -1 && direction != 1) Rf_error("direction: must be -1 or 1");
            status = uncertain ? rm_xprecfft_fft_u(input,n,(int32_t)direction,s,ns,out,m,variance,m,scratch,work,&detail)
                               : rm_xprecfft_fft(input,n,(int32_t)direction,out,m,scratch,work,&detail);
        }
    }
    check(status, &detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP, 2));
    SET_VECTOR_ELT(result, 0, inverse ? real_result(rout,m) : complex_result(out,m));
    if (uncertain) {
        SEXP v = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)(3*m)));
        for (size_t i = 0; i < m; ++i) {
            REAL(v)[3*i] = variance[i].re; REAL(v)[3*i+1] = variance[i].im;
            REAL(v)[3*i+2] = variance[i].cov;
        }
        SET_VECTOR_ELT(result, 1, v); UNPROTECT(1);
    }
    UNPROTECT(1); return result;
}
static SEXP product(const char *op, SEXP args) {
    SEXP a = arg(args,0,2), b = arg(args,1,2), sa = arg(args,2,1), sb = arg(args,3,1);
    size_t n = (size_t)XLENGTH(a)/2, nb = (size_t)XLENGTH(b)/2, work = 0;
    int conv = strcmp(op,"convolve") == 0, uncertain = scalar(args,4) != 0;
    rm_xprecfft_detail detail = {0};
    check(conv ? rm_xprecfft_convolve_scratch_len(n,nb,&work,&detail)
               : rm_xprecfft_deconvolve_scratch_len(n,&work,&detail), &detail);
    size_t m = conv ? n+nb-1 : n;
    if (m > INT_MAX/4) Rf_error("output: outside the R buffer limit");
    rm_xprecfft_double *aa = reals(a), *bb = reals(b);
    rm_xprecfft_double *out = (rm_xprecfft_double *)R_alloc(m ? m : 1,sizeof(*out));
    rm_xprecfft_complex *scratch = (rm_xprecfft_complex *)R_alloc(work ? work : 1,sizeof(*scratch));
    double *variance = (double *)R_alloc(m ? m : 1,sizeof(*variance)), factor = 0;
    int32_t status;
    if (conv) status = uncertain ? rm_xprecfft_convolve_u(aa,n,bb,nb,REAL(sa),(size_t)XLENGTH(sa),REAL(sb),(size_t)XLENGTH(sb),out,m,variance,m,scratch,work,&detail)
                                : rm_xprecfft_convolve(aa,n,bb,nb,out,m,scratch,work,&detail);
    else status = uncertain ? rm_xprecfft_deconvolve_u(aa,n,bb,nb,REAL(sa),(size_t)XLENGTH(sa),out,m,variance,m,scratch,work,&factor,&detail)
                            : rm_xprecfft_deconvolve(aa,n,bb,nb,out,m,scratch,work,&factor,&detail);
    check(status,&detail);
    SEXP result = PROTECT(Rf_allocVector(VECSXP,3));
    SET_VECTOR_ELT(result,0,real_result(out,m));
    if (uncertain) {
        SEXP v = PROTECT(Rf_allocVector(REALSXP,(R_xlen_t)m));
        for (size_t i=0; i<m; ++i) REAL(v)[i] = variance[i];
        SET_VECTOR_ELT(result,1,v); UNPROTECT(1);
    }
    SET_VECTOR_ELT(result,2,Rf_ScalarReal(factor));
    UNPROTECT(1); return result;
}
SEXP rm_call(SEXP operation, SEXP args);
SEXP rm_call(SEXP operation, SEXP args) {
    if (TYPEOF(operation) != STRSXP || XLENGTH(operation) != 1 || TYPEOF(args) != VECSXP)
        Rf_error("operation: expected a name and argument list");
    const char *op = CHAR(STRING_ELT(operation,0));
    rm_xprecfft_detail detail = {0};
    rm_xprecfft_double out = {0,0};
    if (!strcmp(op,"fft") || !strcmp(op,"rfft") || !strcmp(op,"irfft") || !strcmp(op,"czt")) return transform(op,args);
    if (!strcmp(op,"convolve") || !strcmp(op,"deconvolve")) return product(op,args);
    if (!strcmp(op,"new")) { check(rm_xprecfft_new(scalar(args,0),scalar(args,1),&out,&detail),&detail); return real_result(&out,1); }
    if (!strcmp(op,"from")) { check(rm_xprecfft_from(scalar(args,0),&out,&detail),&detail); return real_result(&out,1); }
    if (!strcmp(op,"add")) { check(rm_xprecfft_add(dd(args,0),dd(args,1),&out,&detail),&detail); return real_result(&out,1); }
    if (!strcmp(op,"sub")) { check(rm_xprecfft_sub(dd(args,0),dd(args,1),&out,&detail),&detail); return real_result(&out,1); }
    if (!strcmp(op,"mul")) { check(rm_xprecfft_mul(dd(args,0),dd(args,1),&out,&detail),&detail); return real_result(&out,1); }
    if (!strcmp(op,"div")) { check(rm_xprecfft_div(dd(args,0),dd(args,1),&out,&detail),&detail); return real_result(&out,1); }
    if (!strcmp(op,"neg")) { check(rm_xprecfft_neg(dd(args,0),&out,&detail),&detail); return real_result(&out,1); }
    if (!strcmp(op,"sqrt")) { check(rm_xprecfft_sqrt(dd(args,0),&out,&detail),&detail); return real_result(&out,1); }
    if (!strcmp(op,"hi")) { double v=0; check(rm_xprecfft_hi(dd(args,0),&v,&detail),&detail); return Rf_ScalarReal(v); }
    if (!strcmp(op,"lo")) { double v=0; check(rm_xprecfft_lo(dd(args,0),&v,&detail),&detail); return Rf_ScalarReal(v); }
    if (!strcmp(op,"is_finite")) { int32_t v=0; check(rm_xprecfft_is_finite(dd(args,0),&v,&detail),&detail); return Rf_ScalarLogical(v); }
    if (!strcmp(op,"unit")) {
        rm_xprecfft_complex z;
        check(rm_xprecfft_unit((uint64_t)count(args,0),(uint64_t)count(args,1),&z,&detail),&detail);
        return complex_result(&z,1);
    }
    if (!strcmp(op,"fft_scratch_len")) { size_t v=0; check(rm_xprecfft_fft_scratch_len(count(args,0),&v,&detail),&detail); return Rf_ScalarReal((double)v); }
    if (!strcmp(op,"convolve_scratch_len")) { size_t v=0; check(rm_xprecfft_convolve_scratch_len(count(args,0),count(args,1),&v,&detail),&detail); return Rf_ScalarReal((double)v); }
    if (!strcmp(op,"czt_scratch_len")) { size_t v=0; check(rm_xprecfft_czt_scratch_len(count(args,0),count(args,1),&v,&detail),&detail); return Rf_ScalarReal((double)v); }
    if (!strcmp(op,"deconvolve_scratch_len")) { size_t v=0; check(rm_xprecfft_deconvolve_scratch_len(count(args,0),&v,&detail),&detail); return Rf_ScalarReal((double)v); }
    if (!strcmp(op,"amplitude_phase_uncertainty")) {
        SEXP value = arg(args,0,4), variance = arg(args,1,3);
        if (XLENGTH(value)!=4 || XLENGTH(variance)!=3) Rf_error("value: invalid shape");
        rm_xprecfft_complex *z = complexes(value);
        rm_xprecfft_variance v = {REAL(variance)[0],REAL(variance)[1],REAL(variance)[2]};
        rm_xprecfft_polar_uncertainty polar;
        check(rm_xprecfft_amplitude_phase_uncertainty(*z,v,&polar,&detail),&detail);
        SEXP result = Rf_allocVector(REALSXP,2);
        REAL(result)[0]=polar.amplitude; REAL(result)[1]=polar.phase;
        return result;
    }
    Rf_error("operation: unknown function");
    return R_NilValue;
}
static const R_CallMethodDef methods[] = {
    {"rm_call", (DL_FUNC) &rm_call, 2},
    {NULL, NULL, 0}
};
void R_init_rmathxprecfft(DllInfo *dll);
void R_init_rmathxprecfft(DllInfo *dll) {
    R_registerRoutines(dll, NULL, methods, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
    R_forceSymbols(dll, TRUE);
}
