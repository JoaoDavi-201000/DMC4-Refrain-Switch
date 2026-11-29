/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
#include <algorithm>
#include <cstdint>
#include <cstdio>
#include <exception>
#include <cstdlib>
#include <cstring>
#include <atomic>
#include <memory>
#include <chrono>
#include "switch_guest_policy.hpp"
#include "hotfix008r1_features.hpp"
#include "jit009_metrics.hpp"
#if defined(__SWITCH__)
#include <malloc.h>
#endif
#if defined(__SWITCH__)
#include <switch.h>
#endif

#include "dynarmic/interface/A32/a32.h"
#include "dynarmic/interface/A32/config.h"
#include "dynarmic/interface/A32/coprocessor.h"
#include "dynarmic/interface/exclusive_monitor.h"

namespace touchHLE::cpu {

using VAddr = std::uint32_t;

// Types and functions defined in Rust
extern "C" {
#if defined(__SWITCH__)
void touchHLE_switch_log(const char *message);
#endif
struct touchHLE_Mem;
std::uint8_t touchHLE_cpu_read_u8(touchHLE_Mem *mem, VAddr addr, bool *error);
std::uint16_t touchHLE_cpu_read_u16(touchHLE_Mem *mem, VAddr addr, bool *error);
std::uint32_t touchHLE_cpu_read_u32(touchHLE_Mem *mem, VAddr addr, bool *error);
std::uint64_t touchHLE_cpu_read_u64(touchHLE_Mem *mem, VAddr addr, bool *error);
bool touchHLE_cpu_write_u8(touchHLE_Mem *mem, VAddr addr, std::uint8_t value);
bool touchHLE_cpu_write_u16(touchHLE_Mem *mem, VAddr addr, std::uint16_t value);
bool touchHLE_cpu_write_u32(touchHLE_Mem *mem, VAddr addr, std::uint32_t value);
bool touchHLE_cpu_write_u64(touchHLE_Mem *mem, VAddr addr, std::uint64_t value);
struct touchHLE_DynarmicContext {
  std::array<std::uint32_t, 16> regs;
  std::array<std::uint32_t, 64> extregs;
  std::uint32_t cpsr;
  std::uint32_t fpscr;
};
}

static dmc4::Jit009Metrics jit009;
static std::uint64_t compile_count=0, compile_ns=0, cache_clears=0, code_fetches=0;
extern "C" std::uint64_t touchHLE_dynarmic_compile_begin() {
#if defined(__SWITCH__) && DMC4_R1_JIT_COMPILE_HOOK
  if (compile_count==0) touchHLE_switch_log("R81_FIRST_COMPILE_BEGIN");
#endif
  return std::chrono::duration_cast<std::chrono::nanoseconds>(std::chrono::steady_clock::now().time_since_epoch()).count();
}
extern "C" void touchHLE_dynarmic_compile_end(std::uint64_t start) {
  const auto end=std::chrono::duration_cast<std::chrono::nanoseconds>(std::chrono::steady_clock::now().time_since_epoch()).count();
  compile_count++; compile_ns += end-start;
#if defined(__SWITCH__) && DMC4_R1_JIT_COMPILE_HOOK
  if (compile_count==1) touchHLE_switch_log("R81_FIRST_COMPILE_READY");
#endif
}
extern "C" void touchHLE_dynarmic_compile_detail009(std::uint64_t descriptor,std::uint64_t ir,std::uint64_t emit,std::uint64_t bytes){jit009.compile(descriptor,ir,emit,bytes);}
extern "C" void touchHLE_dynarmic_cache_time009(std::uint64_t ns){jit009.cache_ns+=ns;}
extern "C" void touchHLE_dynarmic_invalidated009(std::uint64_t blocks){jit009.invalidated_blocks+=blocks;}
extern "C" void touchHLE_DynarmicWrapper_jit009_window(char*out,std::uint64_t size){if(size>0)jit009.window(out,size);}
extern "C" void touchHLE_dynarmic_cache_clear() { cache_clears++; jit009.clears++; }
const auto HaltReasonSvc = Dynarmic::HaltReason::UserDefined1;
const auto HaltReasonUndefinedInstruction = Dynarmic::HaltReason::UserDefined2;
const auto HaltReasonBreakpoint = Dynarmic::HaltReason::UserDefined3;

class Environment final : public Dynarmic::A32::UserCallbacks {
public:
  Dynarmic::A32::Jit *cpu = nullptr;
  touchHLE_Mem *mem = nullptr;
  std::uint64_t ticks_remaining;
  uint32_t halting_svc;
  std::uint64_t reads=0,writes=0;

private:
  std::uint8_t MemoryRead8(VAddr vaddr) override {
    reads++;
    bool error;
    auto value = touchHLE_cpu_read_u8(mem, vaddr, &error);
    if (error) {
      cpu->HaltExecution(Dynarmic::HaltReason::MemoryAbort);
    }
    return value;
  }
  std::uint16_t MemoryRead16(VAddr vaddr) override {
    reads++;
    bool error;
    auto value = touchHLE_cpu_read_u16(mem, vaddr, &error);
    if (error) {
      cpu->HaltExecution(Dynarmic::HaltReason::MemoryAbort);
    }
    return value;
  }
  std::uint32_t MemoryRead32(VAddr vaddr) override {
    reads++;
    bool error;
    auto value = touchHLE_cpu_read_u32(mem, vaddr, &error);
    if (error) {
      cpu->HaltExecution(Dynarmic::HaltReason::MemoryAbort);
    }
    return value;
  }
  std::uint64_t MemoryRead64(VAddr vaddr) override {
    reads++;
    bool error;
    auto value = touchHLE_cpu_read_u64(mem, vaddr, &error);
    if (error) {
      cpu->HaltExecution(Dynarmic::HaltReason::MemoryAbort);
    }
    return value;
  }

  std::optional<std::uint32_t> MemoryReadCode(VAddr vaddr) override {
    code_fetches++;
    bool error;
    auto value = touchHLE_cpu_read_u32(mem, vaddr, &error);
    if (error) {
      return std::nullopt;
    } else {
      return value;
    }
  }

  void MemoryWrite8(VAddr vaddr, std::uint8_t value) override {
    writes++;
    if (touchHLE_cpu_write_u8(mem, vaddr, value)) {
      cpu->HaltExecution(Dynarmic::HaltReason::MemoryAbort);
    }
  }
  void MemoryWrite16(VAddr vaddr, std::uint16_t value) override {
    writes++;
    if (touchHLE_cpu_write_u16(mem, vaddr, value)) {
      cpu->HaltExecution(Dynarmic::HaltReason::MemoryAbort);
    }
  }
  void MemoryWrite32(VAddr vaddr, std::uint32_t value) override {
    writes++;
    if (touchHLE_cpu_write_u32(mem, vaddr, value)) {
      cpu->HaltExecution(Dynarmic::HaltReason::MemoryAbort);
    }
  }
  void MemoryWrite64(VAddr vaddr, std::uint64_t value) override {
    writes++;
    if (touchHLE_cpu_write_u64(mem, vaddr, value)) {
      cpu->HaltExecution(Dynarmic::HaltReason::MemoryAbort);
    }
  }

  bool MemoryWriteExclusive8(VAddr, std::uint8_t, std::uint8_t) override {
    std::fprintf(stderr, "MemoryWriteExclusive8: TODO");
#if defined(__SWITCH__)
    cpu->HaltExecution(HaltReasonUndefinedInstruction);
    return false;
#else
    abort();
#endif
  }
  bool MemoryWriteExclusive16(VAddr, std::uint16_t, std::uint16_t) override {
    std::fprintf(stderr, "MemoryWriteExclusive16: TODO");
#if defined(__SWITCH__)
    cpu->HaltExecution(HaltReasonUndefinedInstruction);
    return false;
#else
    abort();
#endif
  }
  bool MemoryWriteExclusive32(VAddr addr, std::uint32_t value,
                              std::uint32_t expected) override {
    // As long as we stay single threaded on the host side,
    // this implementation is OK
    // TODO: revisit once (if) we switch to a host multi-threading
    if (MemoryRead32(addr) != expected) {
      // TODO: implement CAS mechanism or similar
      // (be aware that implementation may need to be platform specific!)
      return false; // Exclusive store may legitimately lose its comparison.
    }
    MemoryWrite32(addr, value);
    return true;
  }
  bool MemoryWriteExclusive64(VAddr, std::uint64_t, std::uint64_t) override {
    std::fprintf(stderr, "MemoryWriteExclusive64: TODO");
#if defined(__SWITCH__)
    cpu->HaltExecution(HaltReasonUndefinedInstruction);
    return false;
#else
    abort();
#endif
  }

  void InterpreterFallback(std::uint32_t, size_t) override {
#if defined(__SWITCH__)
    cpu->HaltExecution(HaltReasonUndefinedInstruction);
#else
    abort(); // TODO
#endif
  }
  void CallSVC(std::uint32_t svc) override {
    halting_svc = svc;
    cpu->HaltExecution(HaltReasonSvc);
  }
  void ExceptionRaised(VAddr pc, Dynarmic::A32::Exception exception) override {
    // MemoryReadCode returned nullopt
    if (exception == Dynarmic::A32::Exception::NoExecuteFault) {
      cpu->HaltExecution(Dynarmic::HaltReason::MemoryAbort);
    } else if (exception == Dynarmic::A32::Exception::UndefinedInstruction) {
      cpu->HaltExecution(HaltReasonUndefinedInstruction);
    } else if (exception == Dynarmic::A32::Exception::Breakpoint) {
      cpu->HaltExecution(HaltReasonBreakpoint);
    } else {
      std::fprintf(stderr, "ExceptionRaised: unexpected exception %u at %x\n",
                   unsigned(exception), pc);
#if defined(__SWITCH__)
      cpu->HaltExecution(HaltReasonUndefinedInstruction);
#else
      abort();
#endif
    }
  }
  void AddTicks(std::uint64_t ticks) override {
    if (ticks > ticks_remaining) {
      ticks_remaining = 0;
      return;
    }
    ticks_remaining -= ticks;
  }
  std::uint64_t GetTicksRemaining() override { return ticks_remaining; }
};

class ArmDynarmicCP15 : public Dynarmic::A32::Coprocessor {
  std::uint32_t addr = 0;

public:
  using CoprocReg = Dynarmic::A32::CoprocReg;

  CallbackOrAccessOneWord CompileSendOneWord(bool two, unsigned opc1,
                                             CoprocReg CRn, CoprocReg CRm,
                                             unsigned opc2) override {
    // Corresponds to `coproc_moveto_Data_Memory_Barrier(0)` according
    // to the Ghidra or `mcr p15,0x0,lr,cr7,cr10,0x5` in the assembly
    if (!two && CRn == CoprocReg::C7 && opc1 == 0 && CRm == CoprocReg::C10 &&
        opc2 == 5) {
      // just return the address to be used as storage
      return &addr;
    }
    return CallbackOrAccessOneWord{};
  }

  // TODO
  std::optional<Callback> CompileInternalOperation(bool, unsigned, CoprocReg,
                                                   CoprocReg, CoprocReg,
                                                   unsigned) override {
    return std::nullopt;
  }
  CallbackOrAccessTwoWords CompileSendTwoWords(bool, unsigned,
                                               CoprocReg) override {
    return CallbackOrAccessTwoWords{};
  }
  CallbackOrAccessOneWord CompileGetOneWord(bool, unsigned, CoprocReg,
                                            CoprocReg, unsigned) override {
    return CallbackOrAccessOneWord{};
  }
  CallbackOrAccessTwoWords CompileGetTwoWords(bool, unsigned,
                                              CoprocReg) override {
    return CallbackOrAccessTwoWords{};
  }
  std::optional<Callback>
  CompileLoadWords(bool, bool, CoprocReg,
                   std::optional<std::uint8_t>) override {
    return std::nullopt;
  }
  std::optional<Callback>
  CompileStoreWords(bool, bool, CoprocReg,
                    std::optional<std::uint8_t>) override {
    return std::nullopt;
  }
};

// One stable C++ array shared by the sparse memory owner and the CPU.
// Publication/decommit occur on the emulator thread while JIT is suspended.
using PageTable = std::array<std::uint8_t *, Dynarmic::A32::UserConfig::NUM_PAGE_TABLE_ENTRIES>;
struct SparseTable { std::shared_ptr<PageTable> pages = std::make_shared<PageTable>(); };
class DynarmicWrapper {
  std::shared_ptr<PageTable> sparse_pages;
  Environment env;
  std::unique_ptr<Dynarmic::A32::Jit> cpu;
  std::unique_ptr<Dynarmic::ExclusiveMonitor> mon;
  std::array<std::uint8_t *, Dynarmic::A32::UserConfig::NUM_PAGE_TABLE_ENTRIES>
      page_table;

public:
  DynarmicWrapper(void *direct_memory_access_ptr, size_t null_page_count, SparseTable *sparse = nullptr) {
    Dynarmic::A32::UserConfig user_config;
    user_config.callbacks = &env;
    user_config.coprocessors[15] = std::make_shared<ArmDynarmicCP15>();
    mon = std::make_unique<Dynarmic::ExclusiveMonitor>(1);
    user_config.global_monitor = mon.get();
    // TODO: only do this in debug builds? it's probably expensive
    user_config.check_halt_on_memory_access = true;
#if defined(__SWITCH__)
    // Keep the JIT reservation modest for a homebrew process. Dynarmic will
    // clear and reuse this cache when it approaches capacity.
    user_config.code_cache_size = 32 * 1024 * 1024;
#endif
    if (direct_memory_access_ptr) {
      // Allow fast accesses to all pages other than the null page, which will
      // fall back to a memory callback, which will then abort execution.
      // TODO: Eventually we should use dynarmic's true fastmem mode, but that
      // requires using mmap/mprotect/etc on the host OS so we can still catch
      // null pointer accesses.
      page_table.fill((std::uint8_t *)direct_memory_access_ptr);
      // Note that the null page size is also defined in src/mem.rs.
      static_assert(1 << Dynarmic::A32::UserConfig::PAGE_BITS == 0x1000);

      if (null_page_count > page_table.size()) {
        printf("Too many null pages, %zu requested but maximum is %zu.",
               null_page_count, page_table.size());
        abort();
      }
      for (size_t i = 0; i < null_page_count; i++) {
        page_table[i] = nullptr;
      }
      user_config.page_table = &page_table;
      user_config.absolute_offset_page_table = true;
    }
    if (sparse) {
      sparse_pages = sparse->pages;
      user_config.page_table = sparse_pages.get();
      user_config.absolute_offset_page_table = false;
      // Every multi-byte width takes callbacks when crossing a page. A null
      // next page must never be speculatively accessed through the host window.
      user_config.detect_misaligned_access_via_page_table = 8 | 16 | 32 | 64;
      user_config.only_detect_misalignment_via_page_table_on_page_boundary = true;
    }
    cpu = std::make_unique<Dynarmic::A32::Jit>(user_config);
    env.cpu = cpu.get();
  }

  void memory_counts(std::uint64_t *out)const{out[0]=env.reads;out[1]=env.writes;}
  const std::uint32_t *regs() const { return &cpu->Regs().front(); }
  std::uint32_t *regs() { return &cpu->Regs().front(); }

  std::uint32_t cpsr() const { return cpu->Cpsr(); }
  void set_cpsr(std::uint32_t cpsr) { cpu->SetCpsr(cpsr); }

  bool failed = false;
  void invalidate_cache_range(VAddr start, std::uint32_t size) {
    jit009.invalidation(start,size);
#if defined(__SWITCH__)
    try { cpu->InvalidateCacheRange(start, size); }
    catch (...) { failed = true; touchHLE_switch_log("R_ERROR_DYNARMIC_INVALIDATE"); }
#else
    cpu->InvalidateCacheRange(start, size);
#endif
  }

  void swap_context(touchHLE_DynarmicContext *context) {
    touchHLE_DynarmicContext tmp = {cpu->Regs(), cpu->ExtRegs(), cpu->Cpsr(),
                                    cpu->Fpscr()};
    cpu->Regs() = context->regs;
    cpu->ExtRegs() = context->extregs;
    cpu->SetCpsr(context->cpsr);
    cpu->SetFpscr(context->fpscr);
    *context = tmp;
  }

  std::int32_t run_or_step(touchHLE_Mem *mem, std::uint64_t *ticks) {
    if (failed) { if (ticks) *ticks = 0; return -2; }
    env.mem = mem;
#if defined(__SWITCH__)
    static bool first_run=true;const bool trace_first=first_run;first_run=false;
    if (trace_first) touchHLE_switch_log("R81_FIRST_JIT_RUN_BEGIN");
#endif
    Dynarmic::HaltReason hr;
    if (ticks) {
      env.ticks_remaining = *ticks;
      hr = cpu->Run();
    } else {
      hr = cpu->Step();
    }
#if defined(__SWITCH__)
    if (trace_first) touchHLE_switch_log("R81_FIRST_JIT_RUN_RETURNED");
#endif
    std::int32_t res;
    if ((!hr && ticks) || (hr == Dynarmic::HaltReason::Step && !ticks)) {
      res = -1;
    } else if (Dynarmic::Has(hr, Dynarmic::HaltReason::MemoryAbort)) {
      res = -2;
    } else if (Dynarmic::Has(hr, HaltReasonUndefinedInstruction)) {
      res = -3;
    } else if (Dynarmic::Has(hr, HaltReasonBreakpoint)) {
      res = -4;
    } else if (Dynarmic::Has(hr, HaltReasonSvc)) {
      res = std::int32_t(env.halting_svc);
    } else {
      printf("unhandled halt reason %u\n", unsigned(hr));
#if defined(__SWITCH__)
      res = -3;
#else
      abort();
#endif
    }
    env.mem = nullptr;
    if (ticks) {
      *ticks = env.ticks_remaining;
    }
    return res;
  }
};

extern "C" {

#if defined(__SWITCH__)
extern void touchHLE_switch_log(const char *message);
static void milestone(const char *message) { touchHLE_switch_log(message); }
static u32 heap_status = 0;
static touchHLE::switch_guest::Backend guest_backend = touchHLE::switch_guest::Backend::Rejected;
extern char *fake_heap_start, *fake_heap_end;
alignas(4096) static char emergency_heap[2 * 1024 * 1024];

// libnx's default consumes almost all available physical memory. Keep a
// bounded native heap so guest physical mappings have a separate budget.
void __libnx_initheap() {
  void *address = nullptr;
  size_t size = 0;
  if (envHasHeapOverride()) {
    address = envGetHeapOverrideAddr(); size = envGetHeapOverrideSize();
  } else {
    u64 total = 0, used = 0;
    Result rc = svcGetInfo(&total, InfoType_TotalMemorySize, CUR_PROCESS_HANDLE, 0);
    if (R_SUCCEEDED(rc)) rc = svcGetInfo(&used, InfoType_UsedMemorySize, CUR_PROCESS_HANDLE, 0);
    if (R_SUCCEEDED(rc) && total > used + 8 * 1024 * 1024) {
      size = std::min<u64>((total - used) / 4, 512 * 1024 * 1024) & ~size_t(0x1fffff);
      while (size >= 0x200000) {
        rc = svcSetHeapSize(&address, size);
        if (R_SUCCEEDED(rc)) break;
        size /= 2; size &= ~size_t(0x1fffff);
      }
    }
    if (address == nullptr) {
      heap_status = R_FAILED(rc) ? rc : 0xfffe0010;
      address = emergency_heap; size = sizeof(emergency_heap);
    }
  }
  fake_heap_start = static_cast<char *>(address);
  fake_heap_end = fake_heap_start + size;
}

std::uint32_t touchHLE_switch_environment() {
  if (heap_status) return heap_status;
  if (appletGetAppletType() != AppletType_Application) return 0xfffe0011;
  u64 total = 0, used = 0, resource = 0;
  Result rc = svcGetInfo(&total, InfoType_TotalMemorySize, CUR_PROCESS_HANDLE, 0);
  if (R_SUCCEEDED(rc)) rc = svcGetInfo(&used, InfoType_UsedMemorySize, CUR_PROCESS_HANDLE, 0);
  if (R_SUCCEEDED(rc)) rc = svcGetInfo(&resource, InfoType_SystemResourceSizeTotal, CUR_PROCESS_HANDLE, 0);
  if (R_FAILED(rc)) return rc;
  char status[200];
  std::snprintf(status, sizeof(status), "R02_MEMORY_INFO: total=%llu used=%llu resource=%llu native_heap=%llu",
      static_cast<unsigned long long>(total), static_cast<unsigned long long>(used),
      static_cast<unsigned long long>(resource), static_cast<unsigned long long>(fake_heap_end - fake_heap_start));
  milestone(status);
  const Handle process = envGetOwnProcessHandle();
  const bool code_svcs = envIsSyscallHinted(0x73) && envIsSyscallHinted(0x77) && envIsSyscallHinted(0x78);
  const bool physical_svcs = envIsSyscallHinted(0x2c) && envIsSyscallHinted(0x2d);
  guest_backend = touchHLE::switch_guest::select(envHasHeapOverride(), fake_heap_end - fake_heap_start,
      total, used, resource, physical_svcs, code_svcs,
      process != INVALID_HANDLE && process != CUR_PROCESS_HANDLE);
  std::snprintf(status, sizeof(status), "R02_BACKEND: selected=%u heap_override=%u process_handle=%u code_svcs=%u physical_svcs=%u applet=%u",
      static_cast<unsigned>(guest_backend), unsigned(envHasHeapOverride()), unsigned(process != INVALID_HANDLE && process != CUR_PROCESS_HANDLE),
      unsigned(code_svcs), unsigned(physical_svcs), unsigned(appletGetAppletType()));
  milestone(status);
  if (guest_backend == touchHLE::switch_guest::Backend::Rejected) return 0xfffe0012;
  return 0;
}

static std::uint32_t reserve_physical_guest(void **out_base, void **out_reservation) {
  constexpr u64 size = 1ull << 32, guard = 4096;
  *out_base = nullptr; *out_reservation = nullptr;
  u64 alias = 0, length = 0;
  Result rc = svcGetInfo(&alias, InfoType_AliasRegionAddress, CUR_PROCESS_HANDLE, 0);
  if (R_SUCCEEDED(rc)) rc = svcGetInfo(&length, InfoType_AliasRegionSize, CUR_PROCESS_HANDLE, 0);
  if (R_FAILED(rc)) return rc;
  if (length < size + 2 * guard || alias > UINT64_MAX - length) return 0xfffe0020;
  char layout[180];
  std::snprintf(layout, sizeof(layout), "R20_ALIAS_LAYOUT: address=0x%llx bytes=%llu virtual_guest_bytes=%llu",
      static_cast<unsigned long long>(alias), static_cast<unsigned long long>(length), static_cast<unsigned long long>(size));
  milestone(layout);
  milestone("R20_ALIAS_RESERVE_BEGIN");
  virtmemLock();
  void *base = nullptr;
  for (u64 cursor = alias, limit = alias + length; cursor < limit;) {
    MemoryInfo info{}; u32 page_info = 0;
    rc = svcQueryMemory(&info, &page_info, cursor);
    if (R_FAILED(rc) || !info.size || info.addr > UINT64_MAX - info.size) break;
    u64 next = info.addr + info.size;
    u64 start = std::max(cursor, info.addr);
    u64 end = std::min(limit, next);
    if ((info.type & MemState_Type) == MemType_Unmapped && end >= start &&
        end - start >= size + 2 * guard) { base = reinterpret_cast<void *>(start + guard); break; }
    if (next <= cursor) break;
    cursor = next;
  }
  VirtmemReservation *reservation = base ? virtmemAddReservation(base, size) : nullptr;
  virtmemUnlock();
  if (!reservation) return R_FAILED(rc) ? rc : 0xfffe0021;
  milestone("R21_ALIAS_RESERVED: virtual only, physical pages committed on demand");
  rc = svcMapPhysicalMemory(base, guard);
  if (R_SUCCEEDED(rc)) {
    volatile u64 *test = static_cast<volatile u64 *>(base);
    *test = 0x123456789abcdef0ull;
    if (*test != 0x123456789abcdef0ull) rc = 0xfffe0022;
    Result unmap = svcUnmapPhysicalMemory(base, guard);
    if (R_FAILED(unmap)) { milestone("R_ERROR_PAGE_TEST_UNMAP: reservation retained"); return unmap; }
  }
  if (R_FAILED(rc)) {
    virtmemLock(); virtmemRemoveReservation(reservation); virtmemUnlock(); return rc;
  }
  milestone("R22_PAGE_TEST_READY: mapped, read/write verified, unmapped");
  *out_base = base; *out_reservation = reservation;
  return 0;
}

struct GuestMemoryCounters100 {
  std::uint64_t map_ops=0, unmap_ops=0, mapped=0, backing=0, peak=0, commits=0, decommits=0;
  std::uint64_t failed_unmaps=0, heap_frees=0, release_frees=0, external_free_bytes=0, shared_frees=0, fragmented_last=0, cached_unused_last=0;
} static guest_memory100;
static void memory_summary100(const char *reason) {
  const InfoType types[]={InfoType_TotalMemorySize,InfoType_UsedMemorySize,InfoType_HeapRegionSize,InfoType_SystemResourceSizeTotal,InfoType_SystemResourceSizeUsed};
  u64 values[5]={};Result results[5]={};
  for(unsigned i=0;i<5;i++)results[i]=svcGetInfo(&values[i],types[i],CUR_PROCESS_HANDLE,0);
  char line[1024];const auto &m=guest_memory100;
  std::snprintf(line,sizeof(line),"MEM100_WINDOW: reason=%s mapped_pages=%llu committed_bytes=%llu map_ops=%llu unmap_ops=%llu backing_live=%llu peak=%llu commits=%llu decommits=%llu total=%llu used=%llu heap=%llu system_total=%llu system_used=%llu info_results=[0x%x,0x%x,0x%x,0x%x,0x%x] granularity=4096",
    reason,(unsigned long long)m.mapped,(unsigned long long)(m.mapped*4096),(unsigned long long)m.map_ops,(unsigned long long)m.unmap_ops,(unsigned long long)m.backing,(unsigned long long)m.peak,(unsigned long long)m.commits,(unsigned long long)m.decommits,
    (unsigned long long)values[0],(unsigned long long)values[1],(unsigned long long)values[2],(unsigned long long)values[3],(unsigned long long)values[4],results[0],results[1],results[2],results[3],results[4]);milestone(line);
  std::snprintf(line,sizeof(line),"MEM100_FREE_ACCOUNTING: heap_frees=%llu release_frees=%llu external_free_bytes=%llu shared_frees=%llu failed_unmaps=%llu fragmentation_retained_pages_last_free=%llu cached_unused_shared_pages_last_free=%llu snapshot_scope=last_shared_free shared_pages_not_decommitted=true",
    (unsigned long long)m.heap_frees,(unsigned long long)m.release_frees,(unsigned long long)m.external_free_bytes,(unsigned long long)m.shared_frees,(unsigned long long)m.failed_unmaps,(unsigned long long)m.fragmented_last,(unsigned long long)m.cached_unused_last);milestone(line);
}
extern "C" void touchHLE_switch_guest_heap_free(std::uint32_t external,std::uint32_t size,std::uint64_t fragmented,std::uint64_t unused) {
  ++guest_memory100.heap_frees;
  if(external){++guest_memory100.release_frees;guest_memory100.external_free_bytes+=size;}
  else{++guest_memory100.shared_frees;guest_memory100.fragmented_last=fragmented;guest_memory100.cached_unused_last=unused;}
  if(guest_memory100.heap_frees%4096==0)memory_summary100("4096_heap_frees");
}
struct LoaderHeapPageOps {
  bool trace;
  LoaderHeapPageOps() {
    static std::atomic<unsigned> calls{0};
    trace = calls.fetch_add(1, std::memory_order_relaxed) == 0;
  }
  void *allocate() {
    if (trace) milestone("R22_HEAP_PAGE_ALLOCATE_BEGIN: 4096-byte aligned backing");
    void *p = memalign(4096, 4096);
    if (p) {std::memset(p, 0, 4096);++guest_memory100.backing;}
    if (trace) milestone(p ? "R22_HEAP_PAGE_ALLOCATED" : "R_ERROR_HEAP_PAGE_OOM");
    return p;
  }
  Result map(void *dst, void *src) {
    if (trace) milestone("R22_HEAP_PAGE_MAP_BEGIN");
    Result rc = svcMapProcessCodeMemory(envGetOwnProcessHandle(), reinterpret_cast<u64>(dst), reinterpret_cast<u64>(src), 4096);
    ++guest_memory100.map_ops;
    if(!rc){++guest_memory100.mapped;guest_memory100.peak=std::max(guest_memory100.peak,guest_memory100.mapped);}
    if (trace) { char line[128]; std::snprintf(line, sizeof(line), "R22_HEAP_PAGE_MAP_RESULT: result=0x%x dst=%p backing=%p", rc, dst, src); milestone(line); }
    return rc;
  }
  Result protect(void *dst) {
    // AliasCodeData RW only. Guest ARM code is interpreted by Dynarmic; this
    // mapping is never executed by the AArch64 CPU and is never RWX.
    if (trace) milestone("R22_HEAP_PAGE_PERMISSION_BEGIN: RW only");
    Result rc = svcSetProcessMemoryPermission(envGetOwnProcessHandle(), reinterpret_cast<u64>(dst), 4096, Perm_Rw);
    if (trace) { char line[100]; std::snprintf(line, sizeof(line), "R22_HEAP_PAGE_PERMISSION_RESULT: 0x%x", rc); milestone(line); }
    return rc;
  }
  Result validate(void *dst) {
    MemoryInfo info{}; u32 page = 0;
    Result rc = svcQueryMemory(&info, &page, reinterpret_cast<u64>(dst));
    if (R_FAILED(rc)) return rc;
    if (trace) { char line[110]; std::snprintf(line, sizeof(line), "R22_HEAP_PAGE_QUERY: result=0x%x perm=0x%x type=0x%x", rc, info.perm, info.type); milestone(line); }
    return info.perm == Perm_Rw && (info.type & MemState_Type) == MemType_ModuleCodeMutable ? 0 : 0xfffe0031;
  }
  Result unmap(void *dst, void *src) {
    Result rc = svcUnmapProcessCodeMemory(envGetOwnProcessHandle(), reinterpret_cast<u64>(dst), reinterpret_cast<u64>(src), 4096);
    ++guest_memory100.unmap_ops;
    if(!rc)--guest_memory100.mapped;
    else ++guest_memory100.failed_unmaps;
    if (R_FAILED(rc)) { char line[120]; std::snprintf(line, sizeof(line), "R_ERROR_HEAP_PAGE_UNMAP: dst=%p result=0x%x backing retained", dst, rc); milestone(line); }
    return rc;
  }
  void release(void *src) { std::free(src);--guest_memory100.backing; }
};

std::uint32_t touchHLE_switch_guest_backend() { return static_cast<unsigned>(guest_backend); }
std::uint32_t touchHLE_switch_commit_guest(void *dst, void **backing) {
  *backing = nullptr;
  if (guest_backend == touchHLE::switch_guest::Backend::Physical) return svcMapPhysicalMemory(dst, 4096);
  if (guest_backend != touchHLE::switch_guest::Backend::LoaderHeap) return 0xfffe0032;
  LoaderHeapPageOps ops;
  touchHLE::switch_guest::Diagnostic diagnostic;
  Result rc = touchHLE::switch_guest::commit(ops, dst, backing, &diagnostic);
  if (R_FAILED(rc)) {
    char detail[420];std::snprintf(detail,sizeof(detail),"MEM100_COMMIT_FAIL: dst=%p stage=%s result=0x%x original_result=0x%x rollback_result=0x%x retained_backing=%u mapped_pages=%llu map_ops=%llu unmap_ops=%llu backing_live=%llu",
      dst,touchHLE::switch_guest::stage_name(diagnostic.stage),rc,diagnostic.original_result,diagnostic.rollback_result,unsigned(*backing!=nullptr),(unsigned long long)guest_memory100.mapped,(unsigned long long)guest_memory100.map_ops,(unsigned long long)guest_memory100.unmap_ops,(unsigned long long)guest_memory100.backing);milestone(detail);memory_summary100("failure");
    char line[160]; std::snprintf(line, sizeof(line), "R_ERROR_GUEST_COMMIT: dst=%p result=0x%x retained_backing=%u", dst, rc, unsigned(*backing != nullptr));
    milestone(line);
  }
  if(!rc&&++guest_memory100.commits%4096==0)memory_summary100("4096_commits");
  return rc;
}
std::uint32_t touchHLE_switch_decommit_guest(void *dst, void **backing) {
  if (guest_backend == touchHLE::switch_guest::Backend::Physical) return svcUnmapPhysicalMemory(dst, 4096);
  if (guest_backend != touchHLE::switch_guest::Backend::LoaderHeap || !*backing) return 0xfffe0032;
  LoaderHeapPageOps ops;
  auto rc=touchHLE::switch_guest::decommit(ops, dst, backing);
  if(rc)memory_summary100("decommit_failure");
  else if(++guest_memory100.decommits%4096==0)memory_summary100("4096_decommits");
  return rc;
}

std::uint32_t touchHLE_switch_reserve_guest(void **out_base, void **out_reservation) {
  if (guest_backend == touchHLE::switch_guest::Backend::Physical) return reserve_physical_guest(out_base, out_reservation);
  *out_base = nullptr; *out_reservation = nullptr;
  if (guest_backend != touchHLE::switch_guest::Backend::LoaderHeap) return 0xfffe0032;
  constexpr u64 size = 1ull << 32, guard = 4096;
  milestone("R20_LOADER_HEAP_RESERVE_BEGIN: 4GiB virtual, malloc backing on demand, no heap resize");
  virtmemLock();
  void *base = virtmemFindAslr(size, guard);
  VirtmemReservation *reservation = base ? virtmemAddReservation(base, size) : nullptr;
  virtmemUnlock();
  if (!reservation) return 0xfffe0021;
  char layout[160]; std::snprintf(layout, sizeof(layout), "R21_LOADER_HEAP_RESERVED: base=%p virtual_bytes=%llu", base, static_cast<unsigned long long>(size));
  milestone(layout);
  void *backing = nullptr;
  milestone("R22_LOADER_HEAP_PAGE_TEST_BEGIN");
  Result rc = touchHLE_switch_commit_guest(base, &backing);
  if (R_SUCCEEDED(rc)) {
    milestone("R22_LOADER_HEAP_PAGE_RW_READY");
    auto *test = static_cast<volatile u64 *>(base);
    *test = 0x123456789abcdef0ull;
    if (*test != 0x123456789abcdef0ull) rc = 0xfffe0022;
    milestone("R22_HEAP_PAGE_UNMAP_BEGIN");
    Result close = touchHLE_switch_decommit_guest(base, &backing);
    if (R_FAILED(close)) { milestone("R_ERROR_PAGE_TEST_UNMAP: backing and reservation retained"); return close; }
  } else if (backing) {
    // Failed rollback: backing is still protected and alias may still be live.
    milestone("R_ERROR_PAGE_TEST_ROLLBACK: backing and reservation retained"); return rc;
  }
  if (R_FAILED(rc)) {
    virtmemLock(); virtmemRemoveReservation(reservation); virtmemUnlock(); return rc;
  }
  milestone("R22_PAGE_TEST_READY: loader heap page mapped RW, read/write verified, unmapped before free");
  *out_base = base; *out_reservation = reservation;
  return 0;
}

std::uint32_t touchHLE_switch_jit_preflight() {
  Jit jit{};
  Result result = jitCreate(&jit, 4096);
  if (R_FAILED(result)) return result;
  milestone("R11_JIT_ALLOCATION_READY");
  auto finish = [&](Result prior) { Result close = jitClose(&jit);
    if (R_FAILED(close)) { char error[80]; std::snprintf(error, sizeof(error), "R_ERROR_JIT_CLOSE: 0x%x", close); milestone(error); return close; } return prior; };
  auto *writable = static_cast<u32 *>(jitGetRwAddr(&jit));
  auto *executable = static_cast<u32 *>(jitGetRxAddr(&jit));
  char aliases[180];
  std::snprintf(aliases, sizeof(aliases), "R11_JIT_ALIASES: mode=%u size=%zu RW=%p RX=%p",
      static_cast<unsigned>(jit.type), jit.size, static_cast<void *>(writable), static_cast<void *>(executable));
  milestone(aliases);
  if (!writable || !executable || writable == executable || jit.size < 4096 ||
      (reinterpret_cast<uintptr_t>(writable) & 4095) ||
      (reinterpret_cast<uintptr_t>(executable) & 4095)) return finish(0xfffe0001);
  result = jitTransitionToWritable(&jit);
  if (R_FAILED(result)) return finish(result);
  MemoryInfo write_info{}; u32 write_page_info = 0;
  result = svcQueryMemory(&write_info, &write_page_info, reinterpret_cast<u64>(writable));
  if (R_FAILED(result)) return finish(result);
  if ((write_info.perm & Perm_Rw) != Perm_Rw || (write_info.perm & Perm_X)) return finish(0xfffe0003);
  writable[0] = 0xd65f03c0; // RET is stored, never called by this preflight.
  armDCacheClean(writable, 4);
  milestone("R12_JIT_WRITE_READY");
  result = jitTransitionToExecutable(&jit);
  if (R_FAILED(result)) return finish(result);
  // RX can be unmapped until the permission transition in SetProcessMemory mode.
  armICacheInvalidate(executable, 4);
  MemoryInfo info{}; u32 page_info = 0;
  result = svcQueryMemory(&info, &page_info, reinterpret_cast<u64>(executable));
  if (R_SUCCEEDED(result) && (!(info.perm & Perm_X) || (info.perm & Perm_W))) result = 0xfffe0002;
  return finish(result);
}
#endif

SparseTable *touchHLE_sparse_table_new() {
  try { return new SparseTable; } catch (...) { return nullptr; }
}
void touchHLE_DynarmicWrapper_diagnostics(std::uint64_t *out) {
  out[0]=compile_count;out[1]=compile_ns;out[2]=cache_clears;out[3]=code_fetches;
#if defined(__SWITCH__)
  out[4]=DMC4_R1_JIT_COMPILE_HOOK;
#else
  out[4]=0; // Host prebuilt core has no compile hook; never fabricate zero compile time.
#endif
}
void touchHLE_sparse_table_delete(SparseTable *table) { delete table; }
void touchHLE_sparse_table_set(SparseTable *table, std::uint32_t page, void *address) {
  if (page >= table->pages->size()) std::abort();
  (*table->pages)[page] = static_cast<std::uint8_t *>(address);
}
void touchHLE_sparse_table_clear(SparseTable *table) { table->pages->fill(nullptr); }
DynarmicWrapper *touchHLE_DynarmicWrapper_new_sparse(SparseTable *table) {
  try { return new DynarmicWrapper(nullptr, 0, table); } catch (...) { return nullptr; }
}
DynarmicWrapper *touchHLE_DynarmicWrapper_new(void *direct_memory_access_ptr,
                                              size_t null_page_count) {
#if defined(__SWITCH__)
  try {
    milestone("R70_CALLBACK_CPU_CREATE_BEGIN");
    auto* wrapper=new DynarmicWrapper(direct_memory_access_ptr, null_page_count);
    milestone("R70_CALLBACK_CPU_CREATE_READY");
    return wrapper;
  } catch (const std::exception &error) {
    char message[240];
    std::snprintf(message, sizeof(message), "R_ERROR_DYNARMIC_INIT: %.180s", error.what());
    milestone(message);
    std::fprintf(stderr, "Dynarmic JIT initialization failed: %s\n", error.what());
    return nullptr;
  } catch (...) {
    milestone("R_ERROR_DYNARMIC_INIT_EXCEPTION");
    return nullptr;
  }
#else
  return new DynarmicWrapper(direct_memory_access_ptr, null_page_count);
#endif
}
void touchHLE_DynarmicWrapper_memory_counts(DynarmicWrapper *cpu,std::uint64_t *out){cpu->memory_counts(out);}
void touchHLE_DynarmicWrapper_delete(DynarmicWrapper *cpu) { delete cpu; }

const std::uint32_t *
touchHLE_DynarmicWrapper_regs_const(const DynarmicWrapper *cpu) {
  return cpu->regs();
}
std::uint32_t *touchHLE_DynarmicWrapper_regs_mut(DynarmicWrapper *cpu) {
  return cpu->regs();
}

std::uint32_t touchHLE_DynarmicWrapper_cpsr(const DynarmicWrapper *cpu) {
  return cpu->cpsr();
}
void touchHLE_DynarmicWrapper_set_cpsr(DynarmicWrapper *cpu,
                                       std::uint32_t cpsr) {
  cpu->set_cpsr(cpsr);
}

void touchHLE_DynarmicWrapper_swap_context(DynarmicWrapper *cpu,
                                           touchHLE_DynarmicContext *context) {
  cpu->swap_context(context);
}

void touchHLE_DynarmicWrapper_invalidate_cache_range(DynarmicWrapper *cpu,
                                                     VAddr start,
                                                     std::uint32_t size) {
  cpu->invalidate_cache_range(start, size);
}

std::int32_t touchHLE_DynarmicWrapper_run_or_step(DynarmicWrapper *cpu,
                                                  touchHLE_Mem *mem,
                                                  std::uint64_t *ticks) {
#if defined(__SWITCH__)
  try { return cpu->run_or_step(mem, ticks); }
  catch (const std::exception &error) {
    milestone("R_ERROR_DYNARMIC_EXCEPTION");
    std::fprintf(stderr, "Dynarmic exception: %s\n", error.what());
    if (ticks) *ticks = 0;
    return -2; // Existing CPU memory/JIT failure path; no C++ unwind into Rust.
  } catch (...) { milestone("R_ERROR_DYNARMIC_UNKNOWN_EXCEPTION"); if (ticks) *ticks = 0; return -2; }
#else
  return cpu->run_or_step(mem, ticks);
#endif
}
}

} // namespace touchHLE::cpu
