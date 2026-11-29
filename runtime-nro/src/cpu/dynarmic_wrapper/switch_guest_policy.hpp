// SPDX-License-Identifier: MPL-2.0
// Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. https://mozilla.org/MPL/2.0/. */
#pragma once
#include <cstddef>
#include <cstdint>
namespace touchHLE::switch_guest {
enum class Backend : unsigned { Rejected, Physical, LoaderHeap };
enum class Stage { Allocate, Map, Protect, Validate, Rollback, Ready };
struct Diagnostic { Stage stage=Stage::Allocate; std::uint32_t original_result=0, rollback_result=0; };
constexpr const char *stage_name(Stage s) {
 switch(s){case Stage::Allocate:return "allocate";case Stage::Map:return "map";case Stage::Protect:return "protect";case Stage::Validate:return "validate";case Stage::Rollback:return "rollback";case Stage::Ready:return "ready";}return "unknown";
}
constexpr Backend select(bool override_heap, std::uint64_t heap_size,
                         std::uint64_t total, std::uint64_t used,
                         std::uint64_t resource, bool physical_svcs,
                         bool code_svcs, bool real_process_handle) {
  if (total < used) return Backend::Rejected;
  // Loader heap is already charged to UsedMemorySize. It is available to
  // malloc, even when uncommitted physical headroom is almost zero.
  if (override_heap)
    return heap_size >= 256ull * 1024 * 1024 && code_svcs && real_process_handle
        ? Backend::LoaderHeap : Backend::Rejected;
  return resource && physical_svcs && total - used >= 128ull * 1024 * 1024
      ? Backend::Physical : Backend::Rejected;
}
// Ops owns SVC calls. Never release backing while its alias remains live.
// On failed rollback the caller must retain both reservation and backing.
template<class Ops>
std::uint32_t commit(Ops &ops, void *destination, void **backing, Diagnostic *details=nullptr) {
  Diagnostic local;auto &d=details?*details:local;d=Diagnostic{};
  *backing = ops.allocate();
  if (!*backing) { d.original_result=0xfffe0030;return d.original_result; }
  d.stage=Stage::Map;
  auto rc = ops.map(destination, *backing);
  if (rc) { d.original_result=rc;ops.release(*backing); *backing = nullptr; return rc; }
  d.stage=Stage::Protect;
  rc = ops.protect(destination);
  if (!rc) {d.stage=Stage::Validate;rc = ops.validate(destination);}
  if (rc) {
    d.original_result=rc;
    auto rollback = ops.unmap(destination, *backing);
    d.rollback_result=rollback;
    if (rollback) {d.stage=Stage::Rollback;return rollback;}
    ops.release(*backing); *backing = nullptr;
  }
  if(!rc)d.stage=Stage::Ready;
  return rc;
}
template<class Ops>
std::uint32_t decommit(Ops &ops, void *destination, void **backing) {
  auto rc = ops.unmap(destination, *backing);
  if (rc) return rc;
  ops.release(*backing); *backing = nullptr;
  return 0;
}
}
