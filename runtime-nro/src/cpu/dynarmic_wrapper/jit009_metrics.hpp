// SPDX-License-Identifier: MPL-2.0
// Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. https://mozilla.org/MPL/2.0/. */
#pragma once
#include <array>
#include <cstdint>
#include <cstdio>
#include <algorithm>
namespace dmc4 {
struct Jit009Metrics {
  struct Entry {std::uint64_t key=0,epoch=0,count=0,ns=0;bool used=false;};
  static constexpr std::size_t capacity=32768;
  std::array<Entry,capacity> descriptors{},pcs{};
  std::uint64_t epoch=1,count=0,first=0,repeat=0,unique=0,unique_pc=0,repeat_pc=0,overflow=0;
  std::uint64_t ir_ns=0,emit_ns=0,cache_ns=0,host_bytes=0,invalidations=0,invalidated_blocks=0,clears=0;
  std::uint32_t invalidate_start=0,invalidate_size=0;
  std::array<std::uint64_t,5> histogram{};
  Entry* lookup(std::array<Entry,capacity>&table,std::uint64_t key){
    auto i=std::size_t((key^(key>>32))*0x9e3779b97f4a7c15ull)&(capacity-1);
    for(std::size_t probe=0;probe<128;probe++,i=(i+1)&(capacity-1)){
      auto&e=table[i];if(!e.used||e.key==key){return &e;}
    }overflow++;return nullptr;
  }
  void compile(std::uint64_t key,std::uint64_t ir,std::uint64_t emit,std::uint64_t bytes){
    count++;ir_ns+=ir;emit_ns+=emit;host_bytes+=bytes;
    auto ns=ir+emit;histogram[ns<100000?0:ns<1000000?1:ns<5000000?2:ns<20000000?3:4]++;
    if(auto*e=lookup(descriptors,key)){
      if(e->used)repeat++;else first++;
      if(e->epoch!=epoch){unique++;e->count=0;e->ns=0;}
      e->used=true;e->key=key;e->epoch=epoch;e->count++;e->ns+=ns;
    }
    if(auto*e=lookup(pcs,std::uint32_t(key))){
      if(e->epoch==epoch)repeat_pc++;else{unique_pc++;e->count=0;e->ns=0;}
      e->used=true;e->key=std::uint32_t(key);e->epoch=epoch;e->count++;e->ns+=ns;
    }
  }
  void invalidation(std::uint32_t start,std::uint32_t size){invalidations++;invalidate_start=start;invalidate_size=size;}
  void window(char*out,std::size_t size){
    std::array<Entry,8> top{};
    for(const auto&e:pcs){if(e.epoch!=epoch)continue;for(std::size_t i=0;i<top.size();i++){if(e.ns>top[i].ns){for(std::size_t j=top.size()-1;j>i;j--)top[j]=top[j-1];top[i]=e;break;}}}
    int written=std::snprintf(out,size,"JIT009_WINDOW: blocks=%llu first_descriptor=%llu repeated_descriptor=%llu unique_descriptors=%llu unique_pc=%llu repeated_pc=%llu tracker_overflow=%llu ir_translate_opt_ns=%llu emit_link_publish_ns=%llu cache_publish_subset_ns=%llu compiled_host_bytes=%llu invalidation_calls=%llu invalidated_blocks=%llu last_range=0x%x+0x%x cache_clear=%llu hist_lt_0p1_1_5_20_ge20_ms=[%llu,%llu,%llu,%llu,%llu] top_pc_by_ns=",
      (unsigned long long)count,(unsigned long long)first,(unsigned long long)repeat,(unsigned long long)unique,(unsigned long long)unique_pc,(unsigned long long)repeat_pc,(unsigned long long)overflow,(unsigned long long)ir_ns,(unsigned long long)emit_ns,(unsigned long long)cache_ns,(unsigned long long)host_bytes,(unsigned long long)invalidations,(unsigned long long)invalidated_blocks,invalidate_start,invalidate_size,(unsigned long long)clears,
      (unsigned long long)histogram[0],(unsigned long long)histogram[1],(unsigned long long)histogram[2],(unsigned long long)histogram[3],(unsigned long long)histogram[4]);
    std::size_t used=written<0?0:std::min(size-1,std::size_t(written));
    for(const auto&e:top){if(!e.used)continue;int n=std::snprintf(out+used,size-used,"0x%08x:%llu:%llu;",std::uint32_t(e.key),(unsigned long long)e.count,(unsigned long long)e.ns);if(n<0)break;used+=std::min(size-used-1,std::size_t(n));}
    epoch++;count=first=repeat=unique=unique_pc=repeat_pc=overflow=0;ir_ns=emit_ns=cache_ns=host_bytes=invalidations=invalidated_blocks=clears=0;histogram.fill(0);
  }
};
}
