// SPDX-FileCopyrightText: Copyright (c) 2022 merryhime <https://mary.rs>
// SPDX-License-Identifier: MIT

#pragma once

#include <algorithm>
#include <cstddef>
#include <cstdint>
#include <new>

#if defined(__SWITCH__)
#    include <cstdio>
#    include <chrono>
#    include <switch.h>
extern "C" void touchHLE_switch_log(const char* message);
extern "C" void touchHLE_dynarmic_cache_time009(std::uint64_t);
struct Dmc4CacheTime009 {std::chrono::steady_clock::time_point start=std::chrono::steady_clock::now();~Dmc4CacheTime009(){touchHLE_dynarmic_cache_time009(std::chrono::duration_cast<std::chrono::nanoseconds>(std::chrono::steady_clock::now()-start).count());}};
#elif defined(_WIN32)
#    define NOMINMAX
#    include <windows.h>
#elif defined(__APPLE__)
#    include <TargetConditionals.h>
#    include <libkern/OSCacheControl.h>
#    include <pthread.h>
#    include <sys/mman.h>
#    include <unistd.h>
#else
#    include <sys/mman.h>
#endif

namespace oaknut {

class CodeBlock {
public:
    explicit CodeBlock(std::size_t size)
        : m_size(size)
    {
#if defined(__SWITCH__)
        const Result rc = jitCreate(&m_jit, size);
        if (R_FAILED(rc)) {
            touchHLE_switch_log("R_ERROR_DYNARMIC_JIT_CREATE");
            std::fprintf(stderr, "Dynarmic jitCreate(%zu) failed: 0x%x\n", size, rc);
            throw std::bad_alloc{};
        }
        m_memory = static_cast<std::uint32_t*>(jitGetRwAddr(&m_jit));
        m_executable_memory = static_cast<std::uint32_t*>(jitGetRxAddr(&m_jit));
        if (m_memory == nullptr || m_executable_memory == nullptr) {
            const Result close = jitClose(&m_jit);
            if (R_FAILED(close)) touchHLE_switch_log("R_ERROR_JIT_ALIAS_CLOSE");
            throw std::bad_alloc{};
        }
#elif defined(_WIN32)
        m_memory = (std::uint32_t*)VirtualAlloc(nullptr, size, MEM_COMMIT, PAGE_EXECUTE_READWRITE);
#elif defined(__APPLE__)
#    if TARGET_OS_IPHONE
        m_memory = (std::uint32_t*)mmap(nullptr, size, PROT_READ | PROT_EXEC, MAP_ANON | MAP_PRIVATE, -1, 0);
#    else
        m_memory = (std::uint32_t*)mmap(nullptr, size, PROT_READ | PROT_WRITE | PROT_EXEC, MAP_ANON | MAP_PRIVATE | MAP_JIT, -1, 0);
#    endif
#elif defined(__NetBSD__)
        m_memory = (std::uint32_t*)mmap(nullptr, size, PROT_MPROTECT(PROT_READ | PROT_WRITE | PROT_EXEC), MAP_ANON | MAP_PRIVATE, -1, 0);
#elif defined(__OpenBSD__)
        m_memory = (std::uint32_t*)mmap(nullptr, size, PROT_READ | PROT_EXEC, MAP_ANON | MAP_PRIVATE, -1, 0);
#else
        m_memory = (std::uint32_t*)mmap(nullptr, size, PROT_READ | PROT_WRITE | PROT_EXEC, MAP_ANON | MAP_PRIVATE, -1, 0);
#endif

        if (m_memory == nullptr)
            throw std::bad_alloc{};
    }

    ~CodeBlock()
    {
        if (m_memory == nullptr)
            return;

#if defined(__SWITCH__)
        const Result rc = jitClose(&m_jit);
        if (R_FAILED(rc)) touchHLE_switch_log("R_ERROR_DYNARMIC_JIT_CLOSE");
        if (R_FAILED(rc)) std::fprintf(stderr, "Dynarmic jitClose failed: 0x%x; process exit will reclaim mappings\n", rc);
#elif defined(_WIN32)
        VirtualFree((void*)m_memory, 0, MEM_RELEASE);
#else
        munmap(m_memory, m_size);
#endif
    }

    CodeBlock(const CodeBlock&) = delete;
    CodeBlock& operator=(const CodeBlock&) = delete;
    CodeBlock(CodeBlock&&) = delete;
    CodeBlock& operator=(CodeBlock&&) = delete;

    std::uint32_t* ptr() const
    {
        return m_memory;
    }

    std::uint32_t* xptr() const
    {
#if defined(__SWITCH__)
        return m_executable_memory;
#else
        return m_memory;
#endif
    }

    void protect()
    {
#if defined(__SWITCH__)
        // CodeMemory permanently maps RW and RX. invalidate() publishes every
        // emitted/relinked range. libnx's repeated transition flushes m_size.
        // Keep its initial publication and the SetProcessMemory fallback.
        if (m_jit.type == JitType_CodeMemory && m_jit.is_executable) return;
        Dmc4CacheTime009 profile;
        const Result rc = jitTransitionToExecutable(&m_jit);
        if (R_FAILED(rc)) {
            touchHLE_switch_log("R_ERROR_DYNARMIC_JIT_EXEC");
            std::fprintf(stderr, "Dynarmic jitTransitionToExecutable failed: 0x%x\n", rc);
            throw std::bad_alloc{};
        }
        if (m_jit.type == JitType_SetProcessMemoryPermission)
            armICacheInvalidate(m_executable_memory, m_size);
#elif defined(__APPLE__) && !TARGET_OS_IPHONE
        pthread_jit_write_protect_np(1);
#elif defined(__APPLE__) || defined(__NetBSD__) || defined(__OpenBSD__)
        mprotect(m_memory, m_size, PROT_READ | PROT_EXEC);
#endif
    }

    void unprotect()
    {
#if defined(__SWITCH__)
        // Aliases stay mapped; no global permission flip is needed in this mode.
        if (m_jit.type == JitType_CodeMemory) return;
        Dmc4CacheTime009 profile;
        const Result rc = jitTransitionToWritable(&m_jit);
        if (R_FAILED(rc)) {
            touchHLE_switch_log("R_ERROR_DYNARMIC_JIT_WRITE");
            std::fprintf(stderr, "Dynarmic jitTransitionToWritable failed: 0x%x\n", rc);
            throw std::bad_alloc{};
        }
#elif defined(__APPLE__) && !TARGET_OS_IPHONE
        pthread_jit_write_protect_np(0);
#elif defined(__APPLE__) || defined(__NetBSD__) || defined(__OpenBSD__)
        mprotect(m_memory, m_size, PROT_READ | PROT_WRITE);
#endif
    }

    void invalidate(std::uint32_t* mem, std::size_t size)
    {
#if defined(__SWITCH__)
        // Integer address arithmetic: RW and RX are distinct alias objects.
        Dmc4CacheTime009 profile;
        const auto rx = reinterpret_cast<std::uintptr_t>(m_executable_memory);
        const auto requested = reinterpret_cast<std::uintptr_t>(mem);
        if (requested < rx || requested - rx > m_size || size > m_size - (requested - rx))
            throw std::bad_alloc{};
        auto* writable = reinterpret_cast<std::uint8_t*>(m_memory) + (requested - rx);
        armDCacheClean(writable, size);
        // SetProcessMemory mode may have RX unmapped during emission. Its
        // transition maps RX later; CodeMemory keeps its RX alias mapped.
        if (m_jit.type == JitType_CodeMemory || m_jit.is_executable)
            armICacheInvalidate(mem, size);
#elif defined(__APPLE__)
        sys_icache_invalidate(mem, size);
#elif defined(_WIN32)
        FlushInstructionCache(GetCurrentProcess(), mem, size);
#else
        static std::size_t icache_line_size = 0x10000, dcache_line_size = 0x10000;

        std::uint64_t ctr;
        __asm__ volatile("mrs %0, ctr_el0"
                         : "=r"(ctr));

        const std::size_t isize = icache_line_size = std::min<std::size_t>(icache_line_size, 4 << ((ctr >> 0) & 0xf));
        const std::size_t dsize = dcache_line_size = std::min<std::size_t>(dcache_line_size, 4 << ((ctr >> 16) & 0xf));

        const std::uintptr_t end = (std::uintptr_t)mem + size;

        for (std::uintptr_t addr = ((std::uintptr_t)mem) & ~(dsize - 1); addr < end; addr += dsize) {
            __asm__ volatile("dc cvau, %0"
                             :
                             : "r"(addr)
                             : "memory");
        }
        __asm__ volatile("dsb ish\n"
                         :
                         :
                         : "memory");

        for (std::uintptr_t addr = ((std::uintptr_t)mem) & ~(isize - 1); addr < end; addr += isize) {
            __asm__ volatile("ic ivau, %0"
                             :
                             : "r"(addr)
                             : "memory");
        }
        __asm__ volatile("dsb ish\nisb\n"
                         :
                         :
                         : "memory");
#endif
    }

    void invalidate_all()
    {
        invalidate(xptr(), m_size);
    }

protected:
    std::uint32_t* m_memory;
    std::size_t m_size = 0;
#if defined(__SWITCH__)
    Jit m_jit{};
    std::uint32_t* m_executable_memory = nullptr;
#endif
};

}  // namespace oaknut
