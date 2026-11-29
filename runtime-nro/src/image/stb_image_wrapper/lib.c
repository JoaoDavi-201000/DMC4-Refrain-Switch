/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
#define STB_IMAGE_IMPLEMENTATION
#define STBI_ONLY_JPEG
#define STBI_ONLY_PNG
#define STBI_ONLY_BMP
#define STBI_ONLY_GIF
#define STBI_NO_STDIO
#ifdef __SWITCH__
/* This target's linked native ELF TLS access loses the TLS offset across
 * __aarch64_read_tp. Keep the original decoder, but serialize its global
 * options/error state through the narrow API below. Other hosts retain TLS. */
#define STBI_NO_THREAD_LOCALS
#endif
#include "../../../vendor/stb/stb_image.h"

#ifdef __SWITCH__
#include <pthread.h>
#include <string.h>
static pthread_mutex_t dmc4_decoder_mutex = PTHREAD_MUTEX_INITIALIZER;
static void dmc4_copy_reason(char *out, size_t capacity, const char *reason) {
    if (!out || !capacity) return;
    if (!reason) reason = "image decoder returned no failure reason";
    size_t n = strlen(reason);
    if (n >= capacity) n = capacity - 1;
    memcpy(out, reason, n);
    out[n] = 0;
}
unsigned char *touchHLE_switch_decode_image_rgba(const unsigned char *bytes,
        int len, int *x, int *y, int *channels, char *reason, size_t capacity) {
    if (reason && capacity) reason[0] = 0;
    if (pthread_mutex_lock(&dmc4_decoder_mutex) != 0) {
        dmc4_copy_reason(reason, capacity, "image decoder mutex lock failed");
        return NULL;
    }
    stbi_convert_iphone_png_to_rgb(1);
    stbi_set_unpremultiply_on_load(1);
    unsigned char *pixels = stbi_load_from_memory(bytes, len, x, y, channels, 4);
    /* Copy while protected: another decode must not replace this reason. */
    if (!pixels) dmc4_copy_reason(reason, capacity, stbi_failure_reason());
    pthread_mutex_unlock(&dmc4_decoder_mutex);
    /* Successful pixels belong to the caller, freed once with stbi_image_free. */
    return pixels;
}
#endif
