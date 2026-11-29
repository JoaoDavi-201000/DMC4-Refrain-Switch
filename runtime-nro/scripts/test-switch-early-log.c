// SPDX-License-Identifier: MPL-2.0
// Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
/* MPL-2.0: native session logger regression driver. */
#include <assert.h>
#include <stdio.h>
#include <string.h>
int touchHLE_switch_early_log(const char*);
int dmc4_session_log100(const char*,int);
int dmc4_legacy_log100(const char*);
int main(int argc,char**argv){
 assert(argc==2);
 assert(dmc4_legacy_log100("run-00000000000000000031.log"));
 assert(dmc4_legacy_log100("startup-010r2-004.log"));
 assert(dmc4_legacy_log100("hang-010r2.log"));
 assert(!dmc4_legacy_log100("user-note.log"));
 assert(!dmc4_legacy_log100("run-31.log"));
 assert(!dmc4_legacy_log100("startup-user-001.log"));
 int result=touchHLE_switch_early_log(argv[1]);
 if(result){printf("native_result=%d\n",result);return result;}
 assert(!dmc4_session_log100("R01_RUST_APPEND: early remains",1));
 char line[2049];memset(line,'v',2048);line[2048]=0;
 for(int i=0;i<700;i++) dmc4_session_log100(line,0);
 assert(!dmc4_session_log100("R_FATAL: durable critical reserve",1));
 assert(!dmc4_session_log100("HANG100: independent append",1));
 return 0;
}
