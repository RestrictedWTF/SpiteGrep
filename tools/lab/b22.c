#include "spitegrep.h"
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <windows.h>

static long long now(void) {
    LARGE_INTEGER value;
    QueryPerformanceCounter(&value);
    return value.QuadPart;
}

static void check(int status, const sg_error *error) {
    if (status) {
        fprintf(stderr, "sg error %d %s\n", status, error->text);
        exit(1);
    }
}

int main(int argc, char **argv) {
    assert(argc == 6 && sg_abi_version() == 1);
    FILE *file = NULL; fopen_s(&file, argv[2], "rb");
    assert(file);
    fseek(file, 0, SEEK_END);
    size_t len = ftell(file);
    rewind(file);
    unsigned char *expected = malloc(len);
    assert(expected && fread(expected, 1, len, file) == len);
    fclose(file);
    uint64_t count = strtoull(argv[3], NULL, 10);
    int mode = atoi(argv[4]);
    size_t budget = strtoull(argv[5], NULL, 10);
    sg_error error;
    sg_result reply;
    sg_session *session = NULL;
    LARGE_INTEGER clock;
    QueryPerformanceFrequency(&clock);
    long long start = now();
    check(sg_open(argv[1], 4, budget, &session, &error), &error);
    printf("%lld\n", (now()-start)*1000000000LL/clock.QuadPart);
    for (int i = 0; i <= 32; i++) {
        start = now();
        int repeats = i && budget && !mode ? 1024 : 1;
        int status = 0;
        for (int j = 0; j < repeats; j++) {
            status = sg_search(session, "PyErr_SetString|PyErr_Format", mode, &reply, &error);
            if (status || reply.matches != count) abort();
        }
        long long elapsed = now()-start;
        check(status, &error);
        assert(reply.matches == count);
        if (mode == SG_LINES) {
            assert(reply.len == len && !memcmp(reply.data, expected, len));
        } else {
            assert(!reply.len && !reply.data);
        }
        printf("%lld\n", elapsed*1000000000LL/clock.QuadPart);
    }
    assert(sg_search(session, "[", mode, &reply, &error) != SG_OK);
    assert(error.text[0] && !reply.matches && !reply.data && !reply.len);
    assert(sg_search(session, "\xff", mode, &reply, NULL) == SG_INVALID);
    assert(sg_search(session, NULL, mode, &reply, NULL) == SG_INVALID);
    assert(sg_search(session, "", 42, &reply, NULL) == SG_INVALID);
    assert(sg_search(NULL, "", mode, &reply, NULL) == SG_INVALID);
    assert(sg_search(session, "", mode, NULL, NULL) == SG_INVALID);
    check(sg_refresh(session, &error), &error);
    check(sg_search(session, "SgMissing_001", SG_LINES, &reply, &error), &error);
    assert(!reply.matches && !reply.len && !reply.data);
    sg_close(session);
    sg_close(NULL);
    session = NULL;
    assert(sg_open(argv[1], 65, 0, &session, &error) == SG_INVALID && !session);
    assert(sg_open(NULL, 1, 0, &session, NULL) == SG_INVALID && !session);
    free(expected);
    return 0;
}
