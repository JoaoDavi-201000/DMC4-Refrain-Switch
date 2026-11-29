// SPDX-License-Identifier: MPL-2.0
// Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
/* MPL-2.0. Use the installed libnx API and AccountUid ABI. */
#include <switch.h>
#include <stdint.h>
_Static_assert(sizeof(AccountUid)==16, "AccountUid ABI changed");
uint32_t dmc4_account100(uint64_t out[2]) {
    out[0]=out[1]=0;
    // A title-override NRO must not inherit its unrelated host game's user.
    uint64_t program=0;
    Result rc=svcGetInfo(&program,InfoType_ProgramId,CUR_PROCESS_HANDLE,0);
    if(R_FAILED(rc)) return rc;
    if(program!=UINT64_C(0x0522F0E08930C000)) return 0;
    rc=accountInitialize(AccountServiceType_Application);
    if(R_FAILED(rc)) return rc;
    AccountUid uid={0}; rc=accountGetPreselectedUser(&uid);
    if(R_SUCCEEDED(rc) && accountUidIsValid(&uid)) {
        out[0]=uid.uid[0]; out[1]=uid.uid[1];
    }
    accountExit(); return rc;
}
