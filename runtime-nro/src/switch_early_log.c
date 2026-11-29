// SPDX-License-Identifier: MPL-2.0
// Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
/* MPL-2.0. Early diagnostics deliberately use the installed SDK C ABI. */
#include <sys/stat.h>
#include <dirent.h>
#include <fcntl.h>
#include <unistd.h>
#include <errno.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>
#include <time.h>

#if defined(__SWITCH__) || defined(DMC4_TEST_SYSCONF)
/* Rust std thread creation requires the page-size query even when the
 * requested 128 KiB stack is already aligned. Horizon pages are 4 KiB.
 * Keep this application-local: no shared SDK/toolchain changes. */
long sysconf(int name) {
    if (name == _SC_PAGESIZE) return 4096;
    errno = EINVAL;
    return -1;
}
#endif

#ifdef __SWITCH__
_Static_assert(_SC_PAGESIZE == 8, "Unsupported Switch SDK sysconf identifier");
_Static_assert(sizeof(ino_t)==2 && sizeof(dev_t)==2, "Unsupported Switch SDK filesystem ABI");
_Static_assert(offsetof(struct dirent,d_type)==2 && offsetof(struct dirent,d_name)==3, "dirent ABI changed");
_Static_assert(sizeof(struct stat)==104 && offsetof(struct stat,st_mode)==4 && offsetof(struct stat,st_size)==16, "stat ABI changed");
#endif

const uint64_t DMC4_SDK_FS_ABI[9] = {
    sizeof(ino_t),sizeof(dev_t),sizeof(struct dirent),offsetof(struct dirent,d_type),
    offsetof(struct dirent,d_name),sizeof(struct stat),offsetof(struct stat,st_mode),
    offsetof(struct stat,st_size),sizeof(off_t)
};


#ifndef DMC4_LOG_ROOT
#define DMC4_LOG_ROOT "sdmc:/switch/dmc4-refrain"
#endif
#define LOG_DIR DMC4_LOG_ROOT "/logs"
#define LOG_PATH LOG_DIR "/latest.log"
#define LOG_CAP (1024u*1024u)
static int early_fd=-1;
static unsigned early_bytes;
static unsigned char writing;
static time_t synced;
static int digits(const char *s,size_t n) { for(size_t i=0;i<n;i++) if(s[i]<'0'||s[i]>'9') return 0; return 1; }
int dmc4_legacy_log100(const char *name) {
    size_t n=strlen(name);
    if(n==28 && !strncmp(name,"run-",4) && digits(name+4,20) && !strcmp(name+24,".log")) return 1;
    if(!strcmp(name,"hang-010.log")||!strcmp(name,"hang-010r1.log")||!strcmp(name,"hang-010r2.log")) return 1;
    if(n==19 && !strncmp(name,"startup-",8) && digits(name+8,3) && name[11]=='-' && digits(name+12,3) && !strcmp(name+15,".log")) return 1;
    if(n==21 && !strncmp(name,"startup-",8) && digits(name+8,3) && name[11]=='r' && (name[12]=='1'||name[12]=='2') && name[13]=='-' && digits(name+14,3) && !strcmp(name+17,".log")) return 1;
    return 0;
}
static void cleanup(void) {
    DIR *dir=opendir(LOG_DIR);if(!dir) return;
    struct dirent *entry;unsigned count=0;
    while((entry=readdir(dir)) && count++<4096) {
        if(!dmc4_legacy_log100(entry->d_name)) continue;
        char path[512];int n=snprintf(path,sizeof(path),LOG_DIR "/%s",entry->d_name);
        struct stat st;
        if(n>0&&(size_t)n<sizeof(path)&&lstat(path,&st)==0&&S_ISREG(st.st_mode)) (void)unlink(path);
    }
    closedir(dir);
}
static int append100(const char *message,int critical,int early) {
    if(!message) return EINVAL;
    if(__atomic_test_and_set(&writing,__ATOMIC_ACQUIRE)) return EBUSY;
    int result=0;
    if(early_fd<0) {
        const char *dirs[]={DMC4_LOG_ROOT,LOG_DIR};
        for(unsigned i=0;i<2;i++){
            if(mkdir(dirs[i],0777)<0&&errno!=EEXIST){result=errno;goto done;}
            struct stat st;if(lstat(dirs[i],&st)<0||!S_ISDIR(st.st_mode)){result=EINVAL;goto done;}
        }
        // Only the first native call truncates the session; Rust/watchdog append.
        cleanup();
        struct stat st;
        if(lstat(LOG_PATH,&st)==0&&!S_ISREG(st.st_mode)){result=EINVAL;goto done;}
        early_fd=open(LOG_PATH,O_WRONLY|O_CREAT|O_TRUNC|O_APPEND,0666);
        if(early_fd<0){result=errno;goto done;}
    }
    size_t len=strnlen(message,2048);
    struct stat st;if(fstat(early_fd,&st)<0){result=errno;goto done;}
    unsigned cap=critical?LOG_CAP:LOG_CAP-16384u;
    if(st.st_size<0||(uint64_t)st.st_size+len+1>cap || (early && early_bytes+len+1>8192u)){result=EFBIG;goto done;}
    char line[2049];memcpy(line,message,len);line[len++]='\n';
    ssize_t count;do{count=write(early_fd,line,len);}while(count<0&&errno==EINTR);
    if(count!=(ssize_t)len){result=count<0?errno:EIO;goto done;}
    if(early) early_bytes+=(unsigned)len;
    struct timespec ts={0};clock_gettime(CLOCK_MONOTONIC,&ts);
    if(critical||ts.tv_sec-synced>=2){if(fsync(early_fd)<0)result=errno;synced=ts.tv_sec;}
done:
    __atomic_clear(&writing,__ATOMIC_RELEASE);return result;
}
int touchHLE_switch_early_log(const char *message){return append100(message,1,1);}
int dmc4_session_log100(const char *message,int critical){return append100(message,critical,0);}
