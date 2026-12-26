#include "spitegrep.h"
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <windows.h>

int main(int argc, char **argv) {
    assert(argc == 8 && sg_abi_version() == 1);
    FILE *file = NULL;
    fopen_s(&file, argv[2], "rb");
    assert(file);
    fseek(file, 0, SEEK_END);
    size_t len = ftell(file);
    rewind(file);
    unsigned char *expected = malloc(len + 1);
    assert(expected && fread(expected, 1, len, file) == len);
    fclose(file);
    const char *glob = strcmp(argv[6], "none") ? argv[6] : NULL;
    unsigned flags = (unsigned)atoi(argv[4]);
    unsigned workers = (unsigned)atoi(argv[5]);
    int n = atoi(argv[7]);
    LARGE_INTEGER start, end, hz;
    QueryPerformanceFrequency(&hz);
    sg_error error;
    sg_bytes bytes = {0};
    for (int i = 0; i < n; ++i) {
        QueryPerformanceCounter(&start);
        int code = sg_search_path(argv[1], argv[3], glob, flags, workers, &bytes, &error);
        QueryPerformanceCounter(&end);
        if (code) fprintf(stderr, "sg error %d %s\n", code, error.text);
        assert(!code && !error.text[0]);
        assert(bytes.len == len && (!len || !memcmp(bytes.data, expected, len)));
        sg_bytes_free(&bytes);
        assert(!bytes.data && !bytes.len);
        printf("%lld\n", (end.QuadPart-start.QuadPart)*1000000000LL/hz.QuadPart);
    }
    sg_bytes_free(&bytes);
    sg_bytes_free(NULL);
    assert(sg_search_path(argv[1], "[", NULL, 0, 1, &bytes, &error) != SG_OK);
    assert(error.text[0] && !bytes.data && !bytes.len);
    assert(sg_search_path(NULL, "", NULL, 0, 1, &bytes, NULL) == SG_INVALID);
    assert(sg_search_path(argv[1], NULL, NULL, 0, 1, &bytes, NULL) == SG_INVALID);
    assert(sg_search_path(argv[1], "", "\xff", 0, 1, &bytes, NULL) == SG_INVALID);
    assert(sg_search_path(argv[1], "", NULL, 128, 1, &bytes, NULL) == SG_INVALID);
    assert(sg_search_path(argv[1], "", NULL, 0, 65, &bytes, NULL) == SG_INVALID);
    assert(sg_search_path(argv[1], "", NULL, 0, 1, NULL, NULL) == SG_INVALID);
    free(expected);
    return 0;
}
