#ifndef XPRECFFT_TEST_REPLAY_H
#define XPRECFFT_TEST_REPLAY_H

/* Replay of the results file for the harness (included by harness.c, so it shares its helpers).
 * The file has one line for each fixture row: R, type, function number, name:case, arguments,
 * results, status, detail, and a last line END with the count of R lines. A floating-point number
 * is 16 hexadecimal digits, an integer is i and its digits, a slice is n and its length then its items;
 * a field with only - is an empty list.
 * The UDFs take double arguments, so a row is replayed only when each input low part is zero.
 * The UDFs give high parts, so the high parts of the results are compared (all bits). */

#define RP_CAP 1024u /* largest count of cells of one input */
#define RP_WANT 4100u
#define RP_SCRATCH 8192.0
#define RP_FIELDS 8u
#define RP_DIFFS 10u
#define RP_DIFF_TEXT 96u

enum { RP_DONE = 0, RP_LOW = 1, RP_BIG = 2, RP_BAD = 3 };

typedef struct {
    char name[48];
    long line;
    uint64_t *a;
    size_t na;
    uint64_t *r;
    size_t nr;
    int status;
    uint64_t want[RP_WANT];
    size_t nwant;
    XLOPER12 *res;
} rp_row;

typedef struct {
    size_t replayed;
    size_t skipped_low;
    size_t skipped_big;
    size_t unregistered;
    size_t differences;
    size_t lines;
    char diff[RP_DIFFS][RP_DIFF_TEXT];
} rp_count;

static XLOPER12 g_rp_cells[3][RP_CAP];
static XLOPER12 g_rp_x[3];
static rp_row g_rp_row;
static rp_count g_rp;

static double rp_double(uint64_t u)
{
    double d = 0.0;
    memcpy(&d, &u, sizeof d);
    return d;
}

/* Reads one token: hexadecimal digits are bits; n and i are followed by decimal digits. */
static uint64_t rp_token(const char *t)
{
    if (t[0] == 'n' || t[0] == 'i') {
        return strtoull(t + 1, NULL, 10);
    }
    return strtoull(t, NULL, 16);
}

/* Splits a list at commas into numbers. Gives NULL when the memory is not there. */
static uint64_t *rp_list(char *text, size_t *count)
{
    *count = 0;
    if (strcmp(text, "-") == 0) {
        return calloc(1u, sizeof(uint64_t));
    }
    size_t n = 1;
    for (const char *p = text; *p != '\0'; p++) {
        n += (size_t)(*p == ',');
    }
    uint64_t *v = calloc(n, sizeof *v);
    char *at = text;
    while (v != NULL && at != NULL && *at != '\0') {
        char *comma = strchr(at, ',');
        if (comma != NULL) {
            *comma = '\0';
        }
        v[(*count)++] = rp_token(at);
        at = comma != NULL ? comma + 1 : NULL;
    }
    return v;
}

/* Puts the high parts of a slice (count numbers, high and low alternate) into input slot s. */
static int rp_slice(size_t s, const uint64_t *v, size_t count)
{
    if (count % 2u != 0u) {
        return RP_BAD;
    }
    if (count / 2u > RP_CAP) {
        return RP_BIG;
    }
    for (size_t i = 0; i < count / 2u; i++) {
        if (v[2u * i + 1u] != 0u) {
            return RP_LOW;
        }
        set_num(&g_rp_cells[s][i], rp_double(v[2u * i]));
    }
    memset(&g_rp_x[s], 0, sizeof g_rp_x[s]);
    g_rp_x[s].xltype = xltypeMulti;
    g_rp_x[s].val.array.lparray = g_rp_cells[s];
    g_rp_x[s].val.array.rows = (int)(count / 2u);
    g_rp_x[s].val.array.columns = 1;
    return RP_DONE;
}

/* A size from a scratch length UDF. Gives 0 when the UDF is missing or gives no number. */
/* The whole-number quotient as a double, for a count that is a multiple of the divisor. */
static double rp_q(size_t num, size_t den)
{
    const size_t quotient = num / den;
    return (double)quotient;
}

static int rp_scratch(HMODULE xll, const char *proc, double n, double m, double *out)
{
    size_udf one = NULL;
    size2_udf two = NULL;
    const XLOPER12 *r = NULL;
    if (m < 0.0) {
        LOAD(one, proc);
        r = one != NULL ? one(n) : NULL;
    } else {
        LOAD(two, proc);
        r = two != NULL ? two(n, m) : NULL;
    }
    if (r == NULL || r->xltype != xltypeNum) {
        return 0;
    }
    *out = r->val.num;
    return 1;
}

static void rp_want_every_other(rp_row *row, size_t n)
{
    for (size_t i = 0; i < n; i++) {
        row->want[i] = row->r[2u * i];
    }
    row->nwant = n;
}

static int rp_unit(HMODULE xll, rp_row *row)
{
    unit_udf f = NULL;
    LOAD(f, "xll_unit");
    if (row->na != 2u || row->nr != 4u) {
        return RP_BAD;
    }
    if (row->a[0] > 9007199254740992u || row->a[1] > 9007199254740992u) {
        return RP_BIG;
    }
    row->res = f((double)row->a[0], (double)row->a[1]);
    memcpy(row->want, row->r, 4u * sizeof row->want[0]);
    row->nwant = 4;
    return RP_DONE;
}

static int rp_rfft(HMODULE xll, rp_row *row)
{
    rfft_udf f = NULL;
    double scratch = 0.0;
    LOAD(f, "xll_rfft");
    if (row->na < 1u || row->a[0] + 1u != row->na || row->nr % 4u != 0u) {
        return RP_BAD;
    }
    const int kind = rp_slice(0, row->a + 1, row->na - 1u);
    if (kind != RP_DONE) {
        return kind;
    }
    if (!rp_scratch(xll, "xll_fft_scratch_len", rp_q(row->na - 1u, 2u), -1.0, &scratch)) {
        return RP_BAD;
    }
    row->res = f(&g_rp_x[0], rp_q(row->nr, 4u), scratch);
    rp_want_every_other(row, row->nr / 2u);
    return RP_DONE;
}

/* Splits the two slices of convolve and deconvolve: a[0] is the first count, then its items, then the second. */
static int rp_two_slices(const rp_row *row, size_t *first, size_t *second)
{
    if (row->na < 2u || row->a[0] + 2u > row->na) {
        return RP_BAD;
    }
    *first = (size_t)row->a[0];
    *second = (size_t)row->a[1u + *first];
    if (2u + *first + *second != row->na) {
        return RP_BAD;
    }
    int kind = rp_slice(0, row->a + 1, *first);
    kind = kind != RP_DONE ? kind : rp_slice(1, row->a + 2u + *first, *second);
    return kind;
}

static int rp_convolve(HMODULE xll, rp_row *row)
{
    pair_udf f = NULL;
    double scratch = 0.0;
    size_t first = 0;
    size_t second = 0;
    LOAD(f, "xll_convolve");
    const int kind = rp_two_slices(row, &first, &second);
    if (kind != RP_DONE) {
        return kind;
    }
    if (row->nr % 2u != 0u || !rp_scratch(xll, "xll_convolve_scratch_len", rp_q(first, 2u), rp_q(second, 2u), &scratch)) {
        return RP_BAD;
    }
    row->res = f(&g_rp_x[0], &g_rp_x[1], rp_q(row->nr, 2u), scratch);
    rp_want_every_other(row, row->nr / 2u);
    return RP_DONE;
}

static int rp_deconvolve(HMODULE xll, rp_row *row)
{
    pair_udf f = NULL;
    double scratch = 0.0;
    size_t first = 0;
    size_t second = 0;
    LOAD(f, "xll_deconvolve");
    const int kind = rp_two_slices(row, &first, &second);
    if (kind != RP_DONE) {
        return kind;
    }
    if (row->nr != first + 1u || !rp_scratch(xll, "xll_deconvolve_scratch_len", rp_q(first, 2u), -1.0, &scratch)) {
        return RP_BAD;
    }
    row->res = f(&g_rp_x[0], &g_rp_x[1], rp_q(first, 2u), scratch);
    rp_want_every_other(row, first / 2u);
    row->want[first / 2u] = row->r[row->nr - 1u]; /* the factor is one plain number */
    row->nwant = first / 2u + 1u;
    return RP_DONE;
}

static int rp_czt(HMODULE xll, rp_row *row)
{
    czt_udf f = NULL;
    double scratch = 0.0;
    LOAD(f, "xll_czt");
    if (row->na < 4u || row->a[3] + 4u != row->na || row->nr % 4u != 0u) {
        return RP_BAD;
    }
    const int kind = rp_slice(0, row->a + 4, row->na - 4u);
    if (kind != RP_DONE) {
        return kind;
    }
    if (!rp_scratch(xll, "xll_czt_scratch_len", rp_q(row->na - 4u, 4u), (double)row->a[2], &scratch)) {
        return RP_BAD;
    }
    row->res = f(&g_rp_x[0], rp_double(row->a[0]), rp_double(row->a[1]), (double)row->a[2], scratch);
    rp_want_every_other(row, row->nr / 2u);
    return RP_DONE;
}

/* Runs one row. Gives RP_DONE when the UDF was called and res and want are set. */
static int rp_call(HMODULE xll, rp_row *row)
{
    const char *n = row->name;
    if (strcmp(n, "unit") == 0) {
        return rp_unit(xll, row);
    }
    if (strcmp(n, "rfft") == 0) {
        return rp_rfft(xll, row);
    }
    if (strcmp(n, "convolve") == 0) {
        return rp_convolve(xll, row);
    }
    if (strcmp(n, "deconvolve") == 0) {
        return rp_deconvolve(xll, row);
    }
    if (strcmp(n, "czt") == 0) {
        return rp_czt(xll, row);
    }
    return RP_BAD;
}

static void rp_note(const rp_row *row, const char *why)
{
    if (g_rp.differences < RP_DIFFS) {
        (void)snprintf(g_rp.diff[g_rp.differences], RP_DIFF_TEXT, "%s:%ld %s", row->name, row->line, why);
    }
    g_rp.differences++;
}

/* Status 0 gives the same bits; any other status gives the mapped error. */
static void rp_compare(const rp_row *row)
{
    const XLOPER12 *r = row->res;
    if (row->status != 0) {
        if (!is_err(r, row->status == RM_XPRECFFT_INVALID_INPUT ? xlerrNum : xlerrValue)) {
            rp_note(row, "no mapped error");
        }
        return;
    }
    if (r == NULL || r->xltype != xltypeMulti || (size_t)r->val.array.rows * (size_t)r->val.array.columns != row->nwant) {
        rp_note(row, "not an array of the right size");
        return;
    }
    for (size_t i = 0; i < row->nwant; i++) {
        const XLOPER12 *c = &r->val.array.lparray[i];
        if (c->xltype != xltypeNum || bits(c->val.num) != row->want[i]) {
            rp_note(row, "different bits");
            return;
        }
    }
}

static int rp_known(HMODULE xll, const char *name)
{
    char proc[80];
    (void)snprintf(proc, sizeof proc, "xll_%s", name);
    return GetProcAddress(xll, proc) != NULL;
}

/* One R line. The line is changed in place. */
static void rp_line(HMODULE xll, char *line)
{
    char *field[RP_FIELDS];
    size_t n = 0;
    char *at = line;
    while (n < RP_FIELDS && at != NULL) {
        field[n++] = at;
        at = strchr(at, '\t');
        if (at != NULL) {
            *at++ = '\0';
        }
    }
    g_rp.lines++;
    if (n < RP_FIELDS) {
        rp_note(&g_rp_row, "short line");
        return;
    }
    rp_row *row = &g_rp_row;
    memset(row, 0, sizeof *row);
    char *colon = strchr(field[3], ':');
    if (colon != NULL) {
        *colon = '\0';
        row->line = strtol(colon + 1, NULL, 10);
    }
    (void)snprintf(row->name, sizeof row->name, "%s", field[3]);
    row->status = (int)strtol(field[6], NULL, 10);
    if (!rp_known(xll, row->name)) {
        g_rp.unregistered++;
        return;
    }
    row->a = rp_list(field[4], &row->na);
    row->r = rp_list(field[5], &row->nr);
    const int kind = row->a != NULL && row->r != NULL ? rp_call(xll, row) : RP_BAD;
    g_rp.skipped_low += (size_t)(kind == RP_LOW);
    g_rp.skipped_big += (size_t)(kind == RP_BIG);
    if (kind == RP_BAD) {
        rp_note(row, "row layout");
    }
    if (kind == RP_DONE) {
        g_rp.replayed++;
        rp_compare(row);
    }
    free(row->a);
    free(row->r);
}

static char *rp_read(const char *path)
{
    FILE *f = fopen(path, "rb");
    if (f == NULL) {
        return NULL;
    }
    (void)fseek(f, 0, SEEK_END);
    const long size = ftell(f);
    (void)fseek(f, 0, SEEK_SET);
    char *text = size >= 0 ? calloc((size_t)size + 1u, 1u) : NULL;
    if (text != NULL && fread(text, 1u, (size_t)size, f) != (size_t)size) {
        free(text);
        text = NULL;
    }
    (void)fclose(f);
    return text;
}

/* Replays every R line of the results file through the UDFs of the DLL. */
static void check_replay(HMODULE xll, const char *path)
{
    char *text = path != NULL ? rp_read(path) : NULL;
    long end = -1;
    check(text != NULL, "the results file is there");
    if (text == NULL) {
        return;
    }
    char *at = text;
    while (*at != '\0') {
        char *next = strchr(at, '\n');
        if (next != NULL) {
            *next = '\0';
        }
        if (at[0] == 'R' && at[1] == '\t') {
            rp_line(xll, at);
        } else if (strncmp(at, "END", 3) == 0) {
            end = strtol(at + 3, NULL, 10);
        }
        at = next != NULL ? next + 1 : at + strlen(at);
    }
    free(text);
    (void)printf("replay: %lu R lines, %lu replayed, %lu not registered yet, %lu input with a low part, %lu input too large, %lu differences\n",
                 (unsigned long)g_rp.lines, (unsigned long)g_rp.replayed, (unsigned long)g_rp.unregistered,
                 (unsigned long)g_rp.skipped_low, (unsigned long)g_rp.skipped_big, (unsigned long)g_rp.differences);
    for (size_t i = 0; i < g_rp.differences && i < RP_DIFFS; i++) {
        (void)printf("replay difference: %s\n", g_rp.diff[i]);
    }
    check(end == (long)g_rp.lines, "END counts the R lines");
    check(g_rp.differences == 0u, "the replay has no difference");
}

#endif
