/* Given the reference data of the comparison and conformity functions, replay each row through the UDF.
   The data files are read in place. A row with an error column must give an Excel error. */
typedef struct { const char *name; const char *file; unsigned valid, invalid; } DataRow;
static DataRow data_rows[] = {
    {"conformity_probability","c",0,0},{"nonconformance_probability","c",0,0},{"acceptance_limits","c",0,0},
    {"guard_band_simple","c",0,0},{"acceptance_limits_guarded","c",0,0},{"conformity_decision","c",0,0},
    {"measurement_capability_index","c",0,0},{"test_uncertainty_ratio","c",0,0},{"consumer_risk","c",0,0},
    {"producer_risk","c",0,0},{"en_number","m",0,0},{"zeta_score","m",0,0},{"z_score","m",0,0},
    {"z_prime_score","m",0,0},{"score_class","m",0,0},{"degree_of_equivalence","m",0,0},
    {"pairwise_degree_of_equivalence","m",0,0},{"degree_of_equivalence_to_weighted_mean","m",0,0},
    {"consistency_chi_square","m",0,0},{"consensus_dersimonian_laird","m",0,0},{"consensus_mandel_paule","m",0,0}
};
#define DATA_ROWS (sizeof data_rows / sizeof data_rows[0])
#define DATA_MAX 64
typedef XLOPER12 *(WINAPI *D2)(double, double);
typedef XLOPER12 *(WINAPI *D3)(double, double, double);
typedef XLOPER12 *(WINAPI *D4)(double, double, double, double);
typedef XLOPER12 *(WINAPI *D5)(double, double, double, double, double);
typedef XLOPER12 *(WINAPI *D6)(double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *D7)(double, double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *DR)(XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *DW)(double, XLOPER12 *, XLOPER12 *);
static double data_number(const char *text) {
    if (strcmp(text, "nan") == 0) { return NAN; }
    if (strcmp(text, "inf") == 0) { return INFINITY; }
    if (strcmp(text, "-inf") == 0) { return -INFINITY; }
    return strtod(text, NULL);
}
/* Split a list of numbers; "-" is an empty list. */
static size_t data_list(char *text, double *values) {
    size_t n = 0; if (strcmp(text, "-") == 0) { return 0; }
    for (const char *token = strtok(text, ", "); token != NULL && n < DATA_MAX; token = strtok(NULL, ", ")) { values[n++] = data_number(token); }
    return n;
}
static void data_range(XLOPER12 *q, XLOPER12 *cells, const double *values, size_t n) {
    for (size_t i = 0; i < n; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
    q->xltype = xltypeMulti; q->val.array.lparray = cells; q->val.array.rows = n == 0 ? 0 : 1; q->val.array.columns = n == 0 ? 1 : (int32_t)n;
}
static XLOPER12 *data_call(FARPROC proc, const char *name, const double *a, size_t n, const double *b, size_t m, double index) {
    static XLOPER12 cells[2][DATA_MAX]; static XLOPER12 q[2]; memset(q, 0, sizeof q);
    if (strcmp(name, "degree_of_equivalence_to_weighted_mean") == 0 || strcmp(name, "consistency_chi_square") == 0 || strncmp(name, "consensus_", 10) == 0) {
        data_range(&q[0], cells[0], a, n); data_range(&q[1], cells[1], b, m);
        if (name[0] == 'd') { DW call; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(index, &q[0], &q[1]); }
        DR call; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(&q[0], &q[1]);
    }
    FARPROC p = proc;
    switch (n) {
    case 2: { D2 c; memcpy((void *)&c, (const void *)&p, sizeof c); return c(a[0], a[1]); }
    case 3: { D3 c; memcpy((void *)&c, (const void *)&p, sizeof c); return c(a[0], a[1], a[2]); }
    case 4: { D4 c; memcpy((void *)&c, (const void *)&p, sizeof c); return c(a[0], a[1], a[2], a[3]); }
    case 5: { D5 c; memcpy((void *)&c, (const void *)&p, sizeof c); return c(a[0], a[1], a[2], a[3], a[4]); }
    case 6: { D6 c; memcpy((void *)&c, (const void *)&p, sizeof c); return c(a[0], a[1], a[2], a[3], a[4], a[5]); }
    case 7: { D7 c; memcpy((void *)&c, (const void *)&p, sizeof c); return c(a[0], a[1], a[2], a[3], a[4], a[5], a[6]); }
    default: return NULL;
    }
}
static int data_close(double got, double want, double tol, int relative) {
    if (isnan(want)) { return isnan(got); }
    if (want > DBL_MAX || want < -DBL_MAX) { return got == want; }
    if (want == 0) { return relative ? got == 0 : fabs(got) <= tol; }
    return fabs(got - want) <= (relative ? tol * fabs(want) : tol);
}
static int data_compare(const XLOPER12 *got, const double *want, size_t n, double tol, int relative) {
    if (got == NULL) { return 0; }
    if (got->xltype == xltypeNum) { return n == 1 && data_close(got->val.num, want[0], tol, relative); }
    if (got->xltype != xltypeMulti || (size_t)got->val.array.rows * (size_t)got->val.array.columns != n) { return 0; }
    for (size_t i = 0; i < n; ++i) {
        const XLOPER12 *cell = &got->val.array.lparray[i];
        if (cell->xltype != xltypeNum || !data_close(cell->val.num, want[i], tol, relative)) { return 0; }
    }
    return 1;
}
/* One data row: the columns are already split. Returns 1 when the UDF agrees with the row. */
static int data_row(HMODULE dll, DataRow *row, char *args_a, char *args_b, double index, char *expected, const char *error, double tol, int relative, int kind) {
    char proc_name[128]; (void)snprintf(proc_name, sizeof proc_name, "xll_%s", row->name); FARPROC proc = GetProcAddress(dll, proc_name);
    double a[DATA_MAX] = {0}; double b[DATA_MAX] = {0}; double want[DATA_MAX] = {0}; size_t n = data_list(args_a, a); size_t m = data_list(args_b, b);
    if (proc == NULL) { return 0; }
    if (strcmp(row->name, "score_class") == 0) { a[1] = (double)kind; n = 2; }
    const XLOPER12 *got = data_call(proc, row->name, a, n, b, m, index);
    if (strcmp(error, "-") != 0) { ++row->invalid; return got != NULL && got->xltype == xltypeErr; }
    ++row->valid;
    if (strcmp(row->name, "conformity_decision") == 0) { want[0] = expected[0] == 'R' ? 1 : 0; size_t k = 1 + data_list(expected + 2, want + 1); return data_compare(got, want, k, tol, relative); }
    return data_compare(got, want, data_list(expected, want), tol, relative);
}
static DataRow *data_find(const char *name) {
    for (size_t i = 0; i < DATA_ROWS; ++i) { if (strcmp(data_rows[i].name, name) == 0) { return &data_rows[i]; } }
    return NULL;
}
static int data_kind(const char *name) {
    static const char *const names[] = {"En", "Zeta", "Z"};
    for (int i = 0; i < 3; ++i) { if (strcmp(name, names[i]) == 0) { return i; } }
    return 3;
}
static size_t data_split(char *line, char **f, size_t max) {
    size_t nf = 0;
    for (char *t = line; nf < max; ) { f[nf++] = t; char *tab = strchr(t, '\t'); if (tab == NULL) { break; } *tab = '\0'; t = tab + 1; }
    return nf;
}
static unsigned data_comparison(HMODULE dll, unsigned *rows_seen) {
    FILE *file = fopen("tests/data/comparison.tsv", "r"); unsigned bad = 0; if (file == NULL) { fputs("missing tests/data/comparison.tsv\n", stderr); return 1; }
    while (fgets(replay_line, sizeof replay_line, file) != NULL) {
        char *f[7]; size_t nf; char *line = replay_line;
        if (line[0] == '#' || strncmp(line, "function", 8) == 0) { continue; }
        nf = data_split(line, f, 7);
        if (nf != 7) { ++bad; continue; }
        f[6][strcspn(f[6], "\r\n")] = '\0';
        DataRow *row = data_find(f[0]); if (row == NULL || row->file[0] != 'm') { continue; }
        int kind = data_kind(f[1]);
        ++*rows_seen;
        double index = data_number(f[4]);
        if (!data_row(dll, row, f[2], f[3], index, f[6], f[5], 1e-12, 1, kind)) { fprintf(stderr, "data difference: %s %s\n", f[0], f[1]); ++bad; }
    }
    fclose(file); return bad;
}
static unsigned data_conformity(HMODULE dll, unsigned *rows_seen) {
    FILE *file = fopen("tests/data/conformity.tsv", "r"); unsigned bad = 0; if (file == NULL) { fputs("missing tests/data/conformity.tsv\n", stderr); return 1; }
    while (fgets(replay_line, sizeof replay_line, file) != NULL) {
        char *f[8]; size_t nf;
        if (replay_line[0] == '#') { continue; }
        nf = data_split(replay_line, f, 8);
        if (nf != 8) { ++bad; continue; }
        f[7][strcspn(f[7], "\r\n")] = '\0';
        char name[64]; (void)snprintf(name, sizeof name, "%s", strcmp(f[0], "decision") == 0 ? "conformity_decision" : f[0]);
        DataRow *row = data_find(name); if (row == NULL || row->file[0] != 'c') { continue; }
        char none[] = "-"; ++*rows_seen;
        if (!data_row(dll, row, f[1], none, 0, f[3], f[2], strtod(f[6], NULL), strcmp(f[5], "rel") == 0, 0)) { fprintf(stderr, "data difference: %s\n", f[0]); ++bad; }
    }
    fclose(file); return bad;
}
/* Rows of f[6] hold the f64 tolerance in the conformity file; the f32 column is not replayed. */
static unsigned data_replay(HMODULE dll) {
    unsigned total = 0; unsigned bad = data_comparison(dll, &total) + data_conformity(dll, &total);
    /* The data file has no invalid row for the pairwise function: a negative uncertainty is invalid. */
    FARPROC pairwise = GetProcAddress(dll, "xll_pairwise_degree_of_equivalence"); const double negative[4] = {1, -1, 2, 1};
    if (pairwise != NULL) { const XLOPER12 *got = data_call(pairwise, "pairwise_degree_of_equivalence", negative, 4, negative, 0, 0); ++data_find("pairwise_degree_of_equivalence")->invalid; if (got == NULL || got->xltype != xltypeErr) { ++bad; } }
    for (size_t i = 0; i < DATA_ROWS; ++i) {
        if (data_rows[i].valid == 0 || data_rows[i].invalid == 0) { fprintf(stderr, "data replay: %s needs a valid and an invalid row\n", data_rows[i].name); ++bad; }
    }
    printf("XLL data replay: %u total, %u differences\n", total, bad); return bad;
}
