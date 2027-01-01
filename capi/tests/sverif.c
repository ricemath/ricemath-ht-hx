/* Copyright (c) 2026 Kevin J. Rice */
/* Independent C reader: oracle values and bounds come only from generated fixtures. */
#include "ricemath_hx.h"
#include <float.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "generated/sverif_calls.h"

static void check(int condition, const char *expression, int line)
{
    if (condition == 0) {
        (void)fprintf(stderr, "C audit failed at line %d: %s\n", line, expression);
        exit(EXIT_FAILURE);
    }
}
#define CHECK(condition) check((condition), #condition, __LINE__)

static double valid_input(const char *field)
{
    if (strcmp(field, "t_hot_in") == 0 || strcmp(field, "t_other_in") == 0) {
        return 200.0;
    }
    if (strcmp(field, "t_hot_out") == 0 || strcmp(field, "t_other_out") == 0) {
        return 150.0;
    }
    if (strcmp(field, "t_cold_in") == 0 || strcmp(field, "t_in") == 0) {
        return 20.0;
    }
    if (strcmp(field, "t_cold_out") == 0 || strcmp(field, "t_out") == 0) {
        return 60.0;
    }
    if (strcmp(field, "p") == 0 || strstr(field, "effectiveness") != NULL) {
        return 0.1;
    }
    return 0.5;
}

static void error_details(void)
{
    const double invalid[] = {NAN, INFINITY, -INFINITY};
    size_t checks = 0;
    for (size_t i = 0; i < sizeof(audit_functions) / sizeof(audit_functions[0]); ++i) {
        const struct audit_function *fn = &audit_functions[i];
        double args[6] = {0};
        double result[3] = {0};
        for (size_t j = 0; j < fn->count; ++j) {
            args[j] = valid_input(fn->fields[j]);
        }
        for (int single = 0; single <= 1; ++single) {
            rm_hx_error_detail detail = {0};
            CHECK(fn->call(single, args, 0, 2, result, &detail) == RM_HX_OK);
            for (size_t j = 0; j < fn->count; ++j) {
                const double saved = args[j];
                for (size_t k = 0; k < sizeof(invalid) / sizeof(invalid[0]); ++k) {
                    args[j] = invalid[k];
                    const int32_t code = fn->call(single, args, 0, 2, result, &detail);
                    CHECK(rm_hx_error_kind(code) == RM_HX_INVALID_INPUT);
                    CHECK(strcmp(detail.field, fn->fields[j]) == 0);
                    CHECK(detail.code == code);
                    CHECK(detail.set == 0);
                    ++checks;
                }
                args[j] = saved;
            }
        }
    }
    (void)printf("C argument audit: %zu nonfinite checks, 37 functions, both precisions\n", checks);
}

static const struct audit_function *find_function(const char *name)
{
    for (size_t i = 0; i < sizeof(audit_functions) / sizeof(audit_functions[0]); ++i) {
        if (strcmp(audit_functions[i].name, name) == 0) {
            return &audit_functions[i];
        }
    }
    CHECK(0);
    return NULL;
}

static int32_t arrangement_of(const char *variant)
{
    static const char *const names[] = {"counterflow", "parallel_flow", "shell_tube_",
        "crossflow_unmixed", "crossflow_cmax_mixed", "crossflow_cmin_mixed",
        "crossflow_both_mixed"};
    for (size_t i = 0; i < sizeof(names) / sizeof(names[0]); ++i) {
        const size_t length = strlen(names[i]);
        if (strncmp(variant, names[i], length) == 0) {
            return (int32_t)i;
        }
    }
    return 0;
}

static void replay_row(char **cells, int single)
{
    const struct audit_function *fn = find_function(cells[0]);
    const char *variant = cells[1];
    const char *shell = strstr(variant, "shell_tube_");
    const uint32_t count = shell != NULL ? (uint32_t)strtoul(shell + 11, NULL, 10)
        : (uint32_t)strtoul(variant, NULL, 10);
    double args[6] = {0};
    double result[3] = {0};
    for (size_t i = 0; i < fn->count; ++i) {
        args[i] = strtod(cells[i + 2], NULL);
    }
    rm_hx_error_detail detail = {0};
    const int32_t code = fn->call(single, args, arrangement_of(variant), count, result, &detail);
    if (strcmp(cells[7], "-") != 0) {
        if (strcmp(cells[7], "NoValue") == 0) {
            CHECK(rm_hx_error_kind(code) == RM_HX_NO_VALUE);
        } else {
            CHECK(strncmp(cells[7], "InvalidInput:", 13) == 0);
            CHECK(rm_hx_error_kind(code) == RM_HX_INVALID_INPUT);
            CHECK(strcmp(detail.field, cells[7] + 13) == 0);
        }
        return;
    }
    CHECK(code == RM_HX_OK);
    size_t field = 0;
    if (strstr(variant, "/t_hot_out") != NULL) {
        field = 1;
    } else if (strstr(variant, "/t_cold_out") != NULL) {
        field = 2;
    }
    const double oracle = strtod(cells[8], NULL);
    const double scale = strtod(cells[10], NULL);
    const double factor = strtod(cells[11], NULL);
    const double epsilon = single != 0 ? (double)FLT_EPSILON : DBL_EPSILON;
    CHECK(fabs(result[field] - oracle) <= factor * epsilon * scale);
}

static void replay(const char *path, int single)
{
    FILE *file = fopen(path, "r");
    if (file == NULL) {
        (void)fprintf(stderr, "Cannot open fixture: %s\n", path);
        exit(EXIT_FAILURE);
    }
    char line[4096];
    size_t rows = 0;
    while (fgets(line, (int)sizeof(line), file) != NULL) {
        CHECK(strchr(line, '\n') != NULL);
        if (line[0] == '#' || strncmp(line, "function\t", 9) == 0) {
            continue;
        }
        char *cells[14] = {NULL};
        size_t columns = 0;
        char *token = strtok(line, "\t\n");
        while (token != NULL && columns < 14) {
            cells[columns++] = token;
            token = strtok(NULL, "\t\n");
        }
        CHECK(columns == 14 && token == NULL);
        replay_row(cells, single);
        ++rows;
    }
    CHECK(ferror(file) == 0 && rows > 0);
    CHECK(fclose(file) == 0);
    (void)printf("C fixture replay: %zu rows (%s)\n", rows, single != 0 ? "f32" : "f64");
}

int main(void)
{
    error_details();
    replay("tests/fixtures/values.tsv", 0);
    replay("tests/fixtures/values_f32.tsv", 1);
    return EXIT_SUCCESS;
}
