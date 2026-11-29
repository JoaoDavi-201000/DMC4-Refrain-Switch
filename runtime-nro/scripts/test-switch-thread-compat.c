// SPDX-License-Identifier: MPL-2.0
// Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
/* MPL-2.0. Exercise the exact application-local sysconf implementation. */
#include <unistd.h>
#include <errno.h>
#include <assert.h>
#include <stdio.h>
int main(void) {
    errno = 0;
    assert(sysconf(_SC_PAGESIZE) == 4096 && errno == 0);
    const long page = sysconf(_SC_PAGESIZE);
    assert((128 * 1024) % page == 0);
    assert(((128 * 1024 + 1 + page - 1) / page) * page == 135168);
    errno = 0;
    assert(sysconf(-1) == -1 && errno == EINVAL);
    errno = 0;
    assert(sysconf(0x7fffffff) == -1 && errno == EINVAL);
    puts("PASS: thread sysconf pagesize/aligned and unaligned stack/error");
    return 0;
}
