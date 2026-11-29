// SPDX-License-Identifier: MPL-2.0
// Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. https://mozilla.org/MPL/2.0/. */
#include <stdint.h>
#include <string.h>
typedef struct { uint32_t connected, generation, buttons, style; int32_t lx,ly,rx,ry; } Dmc4PhysicalInput;
typedef struct { uint32_t connected,generation,style; } Dmc4Connection;
static void dmc4_connection_sample(Dmc4Connection *s, Dmc4PhysicalInput *out, uint32_t connected, uint32_t style, uint32_t buttons, int32_t lx,int32_t ly,int32_t rx,int32_t ry) {
    memset(out,0,sizeof(*out));
    if (connected && (!s->connected || s->style!=style)) {s->generation++;if(!s->generation)s->generation=1;}
    s->connected=connected;s->style=style;out->generation=s->generation;
    if (!connected)return;
    out->connected=1;out->style=style;out->buttons=buttons;out->lx=lx;out->ly=ly;out->rx=rx;out->ry=ry;
}
#ifndef DMC4_INPUT_TEST
#include <switch.h>
void touchHLE_switch_input_read(Dmc4PhysicalInput *out) {
    static PadState pad;static int ready=0;static Dmc4Connection connection;
    if (!ready) {padInitializeDefault(&pad);ready=1;}
    padUpdate(&pad);
    const HidAnalogStickState left=padGetStickPos(&pad,0),right=padGetStickPos(&pad,1);
    const uint64_t keys=padGetButtons(&pad);
    uint32_t buttons=0;
    const uint64_t masks[]={HidNpadButton_A,HidNpadButton_B,HidNpadButton_X,HidNpadButton_Y,HidNpadButton_L,HidNpadButton_R,HidNpadButton_ZL,HidNpadButton_ZR,HidNpadButton_Plus,HidNpadButton_Minus,HidNpadButton_StickR,HidNpadButton_Up,HidNpadButton_Down,HidNpadButton_Left,HidNpadButton_Right};
    for(unsigned i=0;i<15;i++)if(keys&masks[i])buttons|=1u<<i;
    dmc4_connection_sample(&connection,out,padIsConnected(&pad),padGetStyleSet(&pad),buttons,left.x,-left.y,right.x,-right.y);
}
#endif
