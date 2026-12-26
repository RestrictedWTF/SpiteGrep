#ifndef SPITEGREP_H
#define SPITEGREP_H
#include <stdint.h>
#include <stddef.h>
#ifdef __cplusplus
extern "C" {
#endif

typedef struct sg_session sg_session;
typedef struct { uint64_t matches; const uint8_t *data; size_t len; } sg_result;
typedef struct { char text[512]; } sg_error;
enum { SG_OK = 0, SG_INVALID = 1, SG_FAILURE = 2, SG_PANIC = 3 };
enum { SG_COUNT = 0, SG_LINES = 1 };

uint32_t sg_abi_version(void);
int32_t sg_open(const char *root, uint32_t workers, size_t cache_bytes,
                sg_session **out, sg_error *error);
int32_t sg_search(sg_session *session, const char *pattern, uint32_t mode,
                  sg_result *out, sg_error *error);
int32_t sg_refresh(sg_session *session, sg_error *error);
void sg_close(sg_session *session);

typedef struct { uint8_t *data; size_t len; } sg_bytes;
enum {
    SG_PATH_COUNT = 1, SG_PATH_IGNORE_CASE = 2, SG_PATH_FIXED = 4,
    SG_PATH_NUMBER = 8, SG_PATH_HIDDEN = 16, SG_PATH_NO_IGNORE = 32,
    SG_PATH_TEXT = 64
};
int32_t sg_search_path(const char *path, const char *pattern, const char *glob,
                       uint32_t flags, uint32_t workers, sg_bytes *out, sg_error *error);
void sg_bytes_free(sg_bytes *out);

#ifdef __cplusplus
}
#endif
#endif
