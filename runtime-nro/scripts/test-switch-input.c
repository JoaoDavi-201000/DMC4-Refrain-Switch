// SPDX-License-Identifier: MPL-2.0
// Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
/* MPL-2.0. Host fixture for production connection state and FFI layout. */
#define DMC4_INPUT_TEST
#include "../src/switch_input.c"
#include <assert.h>
#include <stddef.h>
#include <stdio.h>
int main(void) {
    _Static_assert(sizeof(Dmc4PhysicalInput)==32,"Rust ABI");
    _Static_assert(offsetof(Dmc4PhysicalInput,lx)==16,"Rust ABI axes");
    Dmc4Connection s={0};Dmc4PhysicalInput out;
    dmc4_connection_sample(&s,&out,0,0,3,32767,10,1,2);assert(!out.connected&&!out.buttons&&!out.lx);
    dmc4_connection_sample(&s,&out,1,7,3,32767,10,1,2);assert(out.connected&&out.generation==1&&out.buttons==3&&out.lx==32767);
    for(int i=0;i<3600;i++){dmc4_connection_sample(&s,&out,1,7,3,32767,10,1,2);assert(out.generation==1);}
    dmc4_connection_sample(&s,&out,0,0,3,32767,10,1,2);assert(!out.connected&&!out.buttons&&!out.lx);
    dmc4_connection_sample(&s,&out,1,7,0,0,0,0,0);assert(out.generation==2);
    dmc4_connection_sample(&s,&out,1,8,0,0,0,0,0);assert(out.generation==3);
    puts("PASS: native input connection ABI, 3600 steady samples, disconnect clearing, reconnect/style generation");
}
