// SPDX-License-Identifier: MPL-2.0
// Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
/* MPL-2.0: test the actual AccountUid wrapper with deterministic fake IDs. */
#include <switch.h>
#include <assert.h>
#include <stdio.h>
uint32_t dmc4_account100(uint64_t out[2]);
static uint64_t title;static Result info_rc,init_rc,user_rc;static AccountUid user;static int initialized,exited;
Result svcGetInfo(uint64_t*out,int kind,uint32_t handle,uint64_t sub){assert(kind==InfoType_ProgramId&&handle==CUR_PROCESS_HANDLE&&sub==0);*out=title;return info_rc;}
Result accountInitialize(int kind){assert(kind==AccountServiceType_Application);initialized++;return init_rc;}
Result accountGetPreselectedUser(AccountUid*out){*out=user;return user_rc;}
void accountExit(void){exited++;}
int main(void){uint64_t out[2];
 title=0x0522f0e08930c000ULL;user=(AccountUid){{1,2}};assert(dmc4_account100(out)==0&&out[0]==1&&out[1]==2&&initialized==1&&exited==1);
 user=(AccountUid){{3,4}};assert(dmc4_account100(out)==0&&out[0]==3&&out[1]==4);
 user=(AccountUid){{0,0}};assert(dmc4_account100(out)==0&&out[0]==0&&out[1]==0);
 user_rc=7;assert(dmc4_account100(out)==7&&out[0]==0&&out[1]==0);user_rc=0;
 init_rc=8;assert(dmc4_account100(out)==8&&out[0]==0&&out[1]==0);init_rc=0;
 int before=initialized;title=0x0100000000001000ULL;assert(dmc4_account100(out)==0&&out[0]==0&&out[1]==0&&initialized==before);
 info_rc=9;assert(dmc4_account100(out)==9&&out[0]==0&&out[1]==0&&initialized==before);
 puts("PASS: 7 account-wrapper cases, NSP UID A/B and direct-NRO default");}
