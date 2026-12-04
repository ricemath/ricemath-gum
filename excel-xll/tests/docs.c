/* Given the guide, compare its example with exported UDFs and its table with registration. */
typedef XLOPER12 *(WINAPI *DocsOne)(double);
typedef XLOPER12 *(WINAPI *DocsThree)(double, double, double);

static int docs_example(HMODULE dll, char lines[4][160]) {
    const char *names[] = {"xll_normal_cdf", "xll_type_b_rectangular",
                           "xll_expanded_uncertainty", "xll_normal_quantile"};
    const char *formulas[] = {"GUM.NORMAL_CDF(1)", "GUM.TYPE_B_RECTANGULAR(2)",
                              "GUM.EXPANDED_UNCERTAINTY(0.2,0.95,10)", "GUM.NORMAL_QUANTILE(0)"};
    const double arguments[] = {1, 2, 0, 0};
    for (size_t i = 0; i < 4; ++i) {
        FARPROC proc = GetProcAddress(dll, names[i]);
        if (proc == NULL) { fprintf(stderr, "XLL docs: missing export %s\n", names[i]); return 0; }
        const XLOPER12 *value;
        if (i == 2) {
            DocsThree call; memcpy((void *)&call, (const void *)&proc, sizeof call); value = call(0.2, 0.95, 10);
        } else {
            DocsOne call; memcpy((void *)&call, (const void *)&proc, sizeof call); value = call(arguments[i]);
        }
        if (value == NULL) { return 0; }
        if (i == 3 && value->xltype == xltypeErr && value->val.err == xlerrNum) {
            (void)snprintf(lines[i], 160, "%s = #NUM!", formulas[i]);
        } else if (i < 3 && value->xltype == xltypeNum) {
            (void)snprintf(lines[i], 160, "%s = %.12g", formulas[i], value->val.num);
        } else { fprintf(stderr, "XLL docs: unexpected result for %s\n", formulas[i]); return 0; }
        puts(lines[i]);
    }
    return 1;
}

static int docs_line(FILE *file, char *line, size_t capacity) {
    if (fgets(line, (int)capacity, file) == NULL) { return 0; }
    size_t len = strlen(line);
    if (len == 0 || len >= capacity) { return 0; }
    if (len == capacity - 1 && line[len - 1] != '\n') { return 0; }
    while (len > 0 && (line[len - 1] == '\n' || line[len - 1] == '\r')) {
        len -= 1;
        line[len] = '\0';
    }
    return 1;
}

static int docs_output(FILE *file, const char *const expected[4]) {
    char line[4096] = "<end of file>";
    const char *wanted[] = {"```text", expected[0], expected[1], expected[2], expected[3], "```"};
    for (size_t i = 0; i < 6; ++i) {
        const char *want = wanted[i];
        if (!docs_line(file, line, sizeof line) || strcmp(line, want) != 0) {
            fprintf(stderr, "XLL docs: example line %lu differs\nexpected: %s\nfound: %s\n", (unsigned long)i, want, line);
            return 0;
        }
    }
    return 1;
}

static unsigned docs_check(HMODULE dll) {
    char expected[4][160];
    if (!docs_example(dll, expected)) { return 1; }
    const char *expected_lines[] = {expected[0], expected[1], expected[2], expected[3]};
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) { fputs("XLL docs: cannot open docs/excel-xll.md\n", stderr); return 1; }
    unsigned documented[sizeof rows / sizeof rows[0]] = {0};
    unsigned markers = 0;
    unsigned errors = 0;
    char line[4096];
    while (docs_line(file, line, sizeof line)) {
        for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
            char entry[160]; (void)snprintf(entry, sizeof entry, "| `%s` |", rows[i].name);
            if (strstr(line, entry) != NULL) { ++documented[i]; }
        }
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
            ++markers;
            if (!docs_output(file, expected_lines)) { ++errors; break; }
        }
    }
    if (ferror(file) != 0) { ++errors; }
    (void)fclose(file);
    if (markers != 1) { fputs("XLL docs: expected one example marker\n", stderr); ++errors; }
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        if (documented[i] != 1) {
            fprintf(stderr, "XLL docs: expected one function table entry for %s, found %u\n", rows[i].name, documented[i]);
            ++errors;
        }
    }
    return errors;
}
