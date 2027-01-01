#ifndef XPRECFFT_TEST_DOCS_H
#define XPRECFFT_TEST_DOCS_H

/* Check of the user document for the harness (included by harness.c, so it shares its helpers).
 * It prints the example lines through the exported UDFs and compares them with the text block
 * that follows the marker line in docs/excel-xll.md. It also checks that the document names each
 * registered Excel id. The path of the document is relative to the working folder of the gate. */

#define DX_PATH "docs/excel-xll.md"
#define DX_MARKER "<!-- expected output of the XLL harness example -->"
#define DX_LINE 400u
#define DX_LINES 8u
#define DX_DOC_CAP 262144u

static XLOPER12 g_dx_cells[3][4];
static XLOPER12 g_dx_ref[3];

/* Writes the cells of a result, with 12 significant digits, or the error name. */
static void dx_format(const XLOPER12 *r, char *dst, size_t cap)
{
    if (r == NULL) {
        (void)snprintf(dst, cap, "(none)");
    } else if (r->xltype == xltypeErr && r->val.err == xlerrNum) {
        (void)snprintf(dst, cap, "#NUM!");
    } else if (r->xltype == xltypeNum) {
        (void)snprintf(dst, cap, "%.12g", r->val.num);
    } else if (r->xltype == xltypeMulti) {
        size_t used = 0;
        dst[0] = '\0';
        const size_t count = (size_t)r->val.array.rows * (size_t)r->val.array.columns;
        for (size_t i = 0; i < count && used + 40u < cap; i++) {
            const int n = snprintf(dst + used, cap - used, i == 0 ? "%.12g" : " %.12g", r->val.array.lparray[i].val.num);
            used += n > 0 ? (size_t)n : 0u;
        }
    } else {
        (void)snprintf(dst, cap, "(other)");
    }
}

/* Makes the example lines: three UDFs of three modules and one error case. */
static size_t dx_make_lines(HMODULE xll, char lines[DX_LINES][DX_LINE])
{
    unit_udf unit = NULL;
    size_udf size = NULL;
    pair_udf conv = NULL;
    LOAD(unit, "xll_unit");
    LOAD(size, "xll_fft_scratch_len");
    LOAD(conv, "xll_convolve");
    if (unit == NULL || size == NULL || conv == NULL) {
        return 0;
    }
    static const double a[3] = {1.0, 2.0, 3.0};
    static const double b[2] = {4.0, 5.0};
    char text[DX_LINE / 2u];
    dx_format(unit(1.0, 8.0), text, sizeof text);
    (void)snprintf(lines[0], DX_LINE, "XPRECFFT.UNIT(1, 8) = %s", text);
    dx_format(size(8.0), text, sizeof text);
    (void)snprintf(lines[1], DX_LINE, "XPRECFFT.FFT_SCRATCH_LEN(8) = %s", text);
    set_multi(&g_dx_ref[0], g_dx_cells[0], a, 1, 3);
    set_multi(&g_dx_ref[1], g_dx_cells[1], b, 1, 2);
    dx_format(conv(&g_dx_ref[0], &g_dx_ref[1], 4.0, 64.0), text, sizeof text);
    (void)snprintf(lines[2], DX_LINE, "XPRECFFT.CONVOLVE({1, 2, 3}, {4, 5}, 4, 64) = %s", text);
    dx_format(unit(1.0, 0.0), text, sizeof text);
    (void)snprintf(lines[3], DX_LINE, "XPRECFFT.UNIT(1, 0) = %s", text);
    return 4u;
}

/* Reads the whole document; gives NULL when it cannot. */
static char *dx_read(void)
{
    FILE *f = fopen(DX_PATH, "rb");
    if (f == NULL) {
        return NULL;
    }
    char *doc = malloc(DX_DOC_CAP);
    if (doc == NULL) {
        (void)fclose(f);
        return NULL;
    }
    const size_t n = fread(doc, 1, DX_DOC_CAP - 1u, f);
    doc[n] = '\0';
    (void)fclose(f);
    return doc;
}

/* Gives the start of the line after the text fence that follows the marker, or NULL. */
static const char *dx_block(const char *doc)
{
    const char *p = strstr(doc, DX_MARKER);
    if (p == NULL) {
        return NULL;
    }
    p = strstr(p, "```text\n");
    return p == NULL ? NULL : p + strlen("```text\n");
}

static void dx_compare(const char *block, const char *flat, size_t count)
{
    const char *p = block;
    for (size_t i = 0; i < count; i++) {
        const char *end = strchr(p, '\n');
        const size_t len = end == NULL ? strlen(p) : (size_t)(end - p);
        const char *line = flat + i * DX_LINE;
        const size_t want = strlen(line);
        if (len != want || strncmp(p, line, want) != 0) {
            (void)printf("FAIL: docs line %lu differs\n  document: %.*s\n  harness:  %s\n", (unsigned long)(i + 1u), (int)len, p, line);
            g_checks++;
            g_failures++;
            return;
        }
        p = end == NULL ? p + len : end + 1;
    }
    check(strncmp(p, "```", 3) == 0, "docs example block has no extra line");
}

static void check_docs(HMODULE xll)
{
    char lines[DX_LINES][DX_LINE];
    const size_t count = dx_make_lines(xll, lines);
    check(count == 4u, "docs example lines are made");
    for (size_t i = 0; i < count; i++) {
        (void)printf("%s\n", lines[i]);
    }
    char *doc = dx_read();
    check(doc != NULL, "docs/excel-xll.md can be read");
    if (doc == NULL) {
        return;
    }
    const char *block = dx_block(doc);
    check(block != NULL, "docs/excel-xll.md has the marker and a text block");
    if (block != NULL && count == 4u) {
        dx_compare(block, lines[0], count);
    }
    for (size_t j = 0; j < g_reg_count; j++) {
        char quoted[TEXT_CAP + 4u];
        (void)snprintf(quoted, sizeof quoted, "`%s`", g_reg[j].name);
        check(strstr(doc, quoted) != NULL, quoted);
    }
    free(doc);
}

#endif
