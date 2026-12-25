/* Turns the repository fixtures into a plain case file that the COBOL test reads.
   Each line: kind, four argument lists, expected list, scale. Numbers are 16 hex
   digits (the bits of a double), so COBOL needs no decimal parser.
   Usage: gen_cases values.tsv rust-reference.txt > cases.txt */
#include "ricemath_xprec_fft.h"
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static void hexlist(const char *text) {
    const char *p = text;
    int first = 1;
    while (*p != '\0') {
        char *end = NULL;
        double v = strtod(p, &end);
        uint64_t bits;
        if (end == p) break;
        memcpy(&bits, &v, sizeof bits);
        printf("%s%016llx", first ? "" : ",", (unsigned long long)bits);
        first = 0;
        p = (*end == ',') ? end + 1 : end;
    }
}

static int is_hard(const char *k) {
    return !strcmp(k, "dft") || !strcmp(k, "rfft") || !strcmp(k, "convolve") ||
           !strcmp(k, "czt") || !strcmp(k, "deconvolve");
}

int main(int argc, char **argv) {
    static char row[1 << 16], ref[1 << 16];
    FILE *fx, *rf;
    long count = 0;
    if (argc != 3) return 2;
    fx = fopen(argv[1], "r");
    rf = fopen(argv[2], "r");
    if (!fx || !rf) return 2;
    while (fgets(row, sizeof row, fx)) {
        char *f[5] = {0}, *s = row, *save;
        int n = 0;
        char *args[4] = {"", "", "", ""};
        if (row[0] == '#' || !strncmp(row, "function", 8)) continue;
        row[strcspn(row, "\r\n")] = '\0';
        while (n < 5) {
            f[n++] = s;
            s = strchr(s, '\t');
            if (!s) break;
            *s++ = '\0';
        }
        if (n < 5) return 3;
        if (!is_hard(f[0]) && strcmp(f[0], "unit")) continue;
        {
            int i = 0;
            for (char *a = strtok_r(f[1], ";", &save); a && i < 4; a = strtok_r(NULL, ";", &save)) args[i++] = a;
        }
        printf("%s", f[0]);
        for (int i = 0; i < 4; i++) { putchar('\t'); hexlist(args[i]); }
        putchar('\t');
        if (is_hard(f[0])) {
            char *tab;
            if (!fgets(ref, sizeof ref, rf)) return 4;
            ref[strcspn(ref, "\r\n")] = '\0';
            tab = strchr(ref, '\t');
            if (!tab || strncmp(ref, f[0], (size_t)(tab - ref)) != 0) return 5;
            tab = strchr(tab + 1, '\t');
            if (!tab) return 5;
            fputs(tab + 1, stdout);
        } else {
            /* unit: the C library answers; it must agree with the fixture first. */
            rm_xprecfft_complex got;
            double want[4];
            double scale = strtod(f[4], NULL);
            char *q = f[3];
            if (rm_xprecfft_unit((uint64_t)strtod(args[0], NULL), (uint64_t)strtod(args[1], NULL), &got, NULL) != 0) return 7;
            for (int i = 0; i < 4; i++) { want[i] = strtod(q, &q); if (*q == ',') q++; }
            if (fabs((got.re.hi - want[0]) + (got.re.lo - want[1])) > scale * 1e-28 ||
                fabs((got.im.hi - want[2]) + (got.im.lo - want[3])) > scale * 1e-28) return 8;
            {
                double v[4] = {got.re.hi, got.re.lo, got.im.hi, got.im.lo};
                for (int i = 0; i < 4; i++) {
                    uint64_t bits;
                    memcpy(&bits, &v[i], sizeof bits);
                    printf("%s%016llx", i ? "," : "", (unsigned long long)bits);
                }
            }
        }
        putchar('\t');
        hexlist(f[4]);
        putchar('\n');
        count++;
    }
    return count > 0 ? 0 : 6;
}
