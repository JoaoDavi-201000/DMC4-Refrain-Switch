// SPDX-License-Identifier: MPL-2.0
// Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. https://mozilla.org/MPL/2.0/. */
#include "../src/cpu/dynarmic_wrapper/switch_guest_policy.hpp"
#include <cassert>
#include <cstdio>
using namespace touchHLE::switch_guest;
struct FaultOps {
  unsigned failure, frees=0; bool live=false;
  void *allocate() { return failure==1 ? nullptr : reinterpret_cast<void*>(0x1000); }
  unsigned map(void*,void*) { if(failure==2) return 2; live=true; return 0; }
  unsigned protect(void*) { return failure==3 || failure==5 ? 3 : 0; }
  unsigned validate(void*) { return failure==4 ? 4 : 0; }
  unsigned unmap(void*,void*) { if(failure==5 || failure==6) return 5; live=false; return 0; }
  void release(void*) { assert(!live); ++frees; }
};
int main() {
  for(unsigned failure=1;failure<=5;++failure){
    FaultOps ops{failure};void *backing=nullptr;Diagnostic d;
    auto rc=commit(ops,nullptr,&backing,&d);assert(rc!=0);
    assert(d.stage==(failure==1?Stage::Allocate:failure==2?Stage::Map:failure==3?Stage::Protect:failure==4?Stage::Validate:Stage::Rollback));
    assert(d.original_result==(failure==1?0xfffe0030u:failure==2?2u:failure==4?4u:3u));
    assert(d.rollback_result==(failure==5?5u:0u));
  }
  // Exact R02 values from Candidate002: a full title launch with precharged
  // loader heap and no SystemResourceSizeTotal must not be rejected.
  assert(select(true,3312275456,3343908864,3339825152,0,true,true,true)==Backend::LoaderHeap);
  assert(select(true,3312275456,3343908864,3339825152,0,true,false,true)==Backend::Rejected);
  assert(select(true,3312275456,3343908864,3339825152,0,true,true,false)==Backend::Rejected);
  assert(select(true,0x8000000,0xc0000000,0xbfffffff,0,true,true,true)==Backend::Rejected);
  assert(select(false,0x20000000,0xc0000000,0x30000000,0x200000,true,false,false)==Backend::Physical);
  assert(select(false,0x20000000,0xc0000000,0x30000000,0,true,true,true)==Backend::Rejected);
  assert(select(false,0,1,2,1,true,true,true)==Backend::Rejected);
  for(unsigned failure=0;failure<=6;++failure) {
    FaultOps ops{failure}; void *backing=nullptr;
    auto rc=commit(ops,reinterpret_cast<void*>(0x100000),&backing);
    if(failure==0 || failure==6) {
      assert(!rc && backing && ops.live && !ops.frees);
      rc=decommit(ops,reinterpret_cast<void*>(0x100000),&backing);
      if(failure==6) { assert(rc && backing && ops.live && !ops.frees); ops.failure=0; rc=decommit(ops,nullptr,&backing); }
      assert(!rc && !backing && !ops.live && ops.frees==1);
    } else if(failure==5) { assert(rc && backing && ops.live && !ops.frees); }
    else { assert(rc && !backing && !ops.live && ops.frees==(failure==1 ? 0u : 1u)); }
  }
  std::puts("PASS: observed R02 accounting, capability/OOM rejection, mapping transaction and every rollback/free invariant");
}
