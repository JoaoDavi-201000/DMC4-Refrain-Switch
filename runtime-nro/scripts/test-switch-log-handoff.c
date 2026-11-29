// SPDX-License-Identifier: MPL-2.0
// Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
/* MPL-2.0. Simulate an SD filesystem that disallows a second writer. */
#include <fcntl.h>
#include <stdarg.h>
#include <errno.h>
#include <string.h>
#include <unistd.h>
static int writer_opens,sync_fail;
int dmc4_test_writer_opens(void){return writer_opens;}
void dmc4_test_sync_fail(int enabled){sync_fail=enabled;}
extern int __real_open(const char*,int,...);
extern int __real_open64(const char*,int,...);
extern int __real_fsync(int);
static int denied(const char *p,int flags){
 if(strstr(p,"/latest.log")&&(flags&(O_WRONLY|O_RDWR))){writer_opens++;if(writer_opens>1){errno=EIO;return 1;}}
 return 0;
}
int __wrap_open(const char *p,int flags,...){
 mode_t mode=0;if(flags&O_CREAT){va_list a;va_start(a,flags);mode=va_arg(a,int);va_end(a);}
 if(denied(p,flags))return -1;return __real_open(p,flags,mode);
}
int __wrap_open64(const char *p,int flags,...){
 mode_t mode=0;if(flags&O_CREAT){va_list a;va_start(a,flags);mode=va_arg(a,int);va_end(a);}
 if(denied(p,flags))return -1;return __real_open64(p,flags,mode);
}
int __wrap_fsync(int fd){if(sync_fail){errno=EIO;return -1;}return __real_fsync(fd);}
