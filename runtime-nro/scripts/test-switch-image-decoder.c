// SPDX-License-Identifier: MPL-2.0
// Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
/* Synthetic original regression fixtures only; no Capcom assets. */
#include <assert.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
extern unsigned char *touchHLE_switch_decode_image_rgba(const unsigned char *, int, int *, int *, int *, char *, size_t);
extern void stbi_image_free(void *);
static const unsigned char normal_png[] = {137,80,78,71,13,10,26,10,0,0,0,13,73,72,68,82,0,0,0,1,0,0,0,1,8,6,0,0,0,31,21,196,137,0,0,0,13,73,68,65,84,120,156,99,8,208,16,105,0,0,2,101,1,13,228,25,107,219,0,0,0,0,73,69,78,68,174,66,96,130};
static const unsigned char cgbi_png[] = {137,80,78,71,13,10,26,10,0,0,0,4,67,103,66,73,64,160,96,130,191,117,117,165,0,0,0,13,73,72,68,82,0,0,0,1,0,0,0,1,8,6,0,0,0,31,21,196,137,0,0,0,7,73,68,65,84,99,16,209,8,104,0,0,199,59,107,89,0,0,0,0,73,69,78,68,174,66,96,130};
static void check(const unsigned char *data, size_t len, int cgbi) {
 int x=0,y=0,c=0;char reason[128];memset(reason,0x55,sizeof(reason));
 unsigned char *p=touchHLE_switch_decode_image_rgba(data,(int)len,&x,&y,&c,reason,sizeof(reason));
 assert(p && x==1 && y==1 && reason[0]==0);
 if(cgbi){assert(p[0]==(80*255+64)/128 && p[1]==(40*255+64)/128 && p[2]==(20*255+64)/128 && p[3]==128);}
 else{assert(p[0]==80 && p[1]==40 && p[2]==20 && p[3]==128);}
 stbi_image_free(p);
}
static void *worker(void *arg) {
 (void)arg;
 for(int i=0;i<100;i++){
  check(normal_png,sizeof(normal_png),0);check(cgbi_png,sizeof(cgbi_png),1);
  int x=0,y=0,c=0;char reason[8];char saved[8];
  unsigned char invalid[2]={0,1};
  unsigned char *p=touchHLE_switch_decode_image_rgba(invalid,2,&x,&y,&c,reason,sizeof(reason));
  assert(!p && reason[0] && reason[7]==0);memcpy(saved,reason,sizeof(saved));
  check(cgbi_png,sizeof(cgbi_png),1);assert(!memcmp(saved,reason,sizeof(saved)));
 }
 return NULL;
}
int main(int argc,char **argv){
 if(argc==2 && !strcmp(argv[1],"--stdin")){
  size_t cap=1048576,len=0;unsigned char *b=malloc(cap);assert(b);
  len=fread(b,1,cap,stdin);assert(len>0 && len<cap);
  int x=0,y=0,c=0;char reason[128];
  unsigned char *p=touchHLE_switch_decode_image_rgba(b,(int)len,&x,&y,&c,reason,sizeof(reason));
  if(!p){fprintf(stderr,"decode failed: %s\n",reason);return 1;}
  printf("PASS: private input decoded in memory; width=%d height=%d channels=%d\n",x,y,c);
  stbi_image_free(p);free(b);return 0;
 }
 pthread_t threads[4];for(int i=0;i<4;i++)assert(!pthread_create(&threads[i],NULL,worker,NULL));
 for(int i=0;i<4;i++)assert(!pthread_join(threads[i],NULL));
 puts("PASS: serialized Switch decoder, 1x1 PNG/CgBI RGBA, 4 concurrent callers, owned/truncated error strings, corrupt input recovery, pixel ownership/free");
 return 0;
}
