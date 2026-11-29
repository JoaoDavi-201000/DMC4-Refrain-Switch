/* MPL-2.0. Host fixture: libnx stat opens a reader; writable handles exclude other opens. */
#define _LARGEFILE64_SOURCE
#include <fcntl.h>
#include <sys/stat.h>
#include <stdarg.h>
#include <string.h>
#include <errno.h>
#include <unistd.h>
static struct {int fd,write;char path[4096];} handles[128];
static int active;
extern int __real_open(const char*,int,...),__real_open64(const char*,int,...),__real_close(int);
extern int __real_stat64(const char*,struct stat64*),__real_lstat64(const char*,struct stat64*);
static int conflict(const char*p,int write){for(int i=0;i<active;i++)if(!strcmp(p,handles[i].path)&&(write||handles[i].write)){errno=EIO;return 1;}return 0;}
static int tracked(const char*p,int flags,int mode,int wide){int writing=(flags&O_ACCMODE)!=O_RDONLY;if(conflict(p,writing))return -1;int fd=wide?__real_open64(p,flags,mode):__real_open(p,flags,mode);if(fd>=0){if(active==128){__real_close(fd);errno=EMFILE;return -1;}handles[active].fd=fd;handles[active].write=writing;strncpy(handles[active].path,p,4095);handles[active].path[4095]=0;active++;}return fd;}
int __wrap_open(const char*p,int flags,...){int mode=0;if(flags&O_CREAT){va_list a;va_start(a,flags);mode=va_arg(a,int);va_end(a);}return tracked(p,flags,mode,0);}
int __wrap_open64(const char*p,int flags,...){int mode=0;if(flags&O_CREAT){va_list a;va_start(a,flags);mode=va_arg(a,int);va_end(a);}return tracked(p,flags,mode,1);}
int __wrap_close(int fd){int r=__real_close(fd);for(int i=0;i<active;i++)if(handles[i].fd==fd){handles[i]=handles[--active];break;}return r;}
int __wrap_stat64(const char*p,struct stat64*s){if(conflict(p,0))return -1;return __real_stat64(p,s);}
int __wrap_lstat64(const char*p,struct stat64*s){if(conflict(p,0))return -1;return __real_lstat64(p,s);}
