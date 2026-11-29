#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
"""Compare built Rust pthread attributes with SDK constants; no Switch execution."""
from pathlib import Path
import argparse,subprocess,struct,json,hashlib
p=argparse.ArgumentParser()
for n in ['toolchain','cargo-target','target-json','out']:p.add_argument('--'+n,type=Path,required=True)
p.add_argument('--expect-mismatch',action='store_true')
a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
names=['attr_size','attr_align','thread_size','thread_align','sc_pagesize']
c='#include <pthread.h>\n#include <unistd.h>\n#include <stdint.h>\nconst uint64_t DMC4_THREAD_ABI[]={sizeof(pthread_attr_t),_Alignof(pthread_attr_t),sizeof(pthread_t),_Alignof(pthread_t),_SC_PAGESIZE};\n'
(a.out/'sdk.c').write_text(c)
subprocess.run(['aarch64-none-elf-gcc','-fdata-sections','-c',str(a.out/'sdk.c'),'-o',str(a.out/'sdk.o')],check=True)
def extract(obj,dest):
 subprocess.run(['aarch64-none-elf-objcopy','--dump-section','.rodata.DMC4_THREAD_ABI='+str(dest),str(obj)],check=True)
 return dict(zip(names,struct.unpack('<5Q',dest.read_bytes())))
sdk=extract(a.out/'sdk.o',a.out/'sdk.bin')
assert sdk==dict(attr_size=24,attr_align=8,thread_size=8,thread_align=8,sc_pagesize=8),sdk
rs='''#![no_std]
#![feature(rustc_private)]
extern crate libc;
use core::mem::{size_of,align_of};
#[unsafe(no_mangle)]
pub static DMC4_THREAD_ABI:[u64;5]=[size_of::<libc::pthread_attr_t>()as u64,align_of::<libc::pthread_attr_t>()as u64,size_of::<libc::pthread_t>()as u64,align_of::<libc::pthread_t>()as u64,libc::_SC_PAGESIZE as u64];
'''
(a.out/'rust.rs').write_text(rs)
libs=sorted(a.cargo_target.rglob('*.rmeta'))
core=next(x for x in libs if x.name.startswith('libcore-'))
builtins=next(x for x in libs if x.name.startswith('libcompiler_builtins-'))
all_libcs=[x for x in libs if x.name.startswith('liblibc-')];assert all_libcs
# The isolated cache also preserves older009 metadata. Check both current010
# libc feature variants, not obsolete artifacts linked to the old std hash.
groups={}
for x in all_libcs:
 features=json.loads((x.parent.parent/'fingerprint/lib-libc.json').read_text())['features']
 if features not in groups or x.stat().st_mtime_ns>groups[features].stat().st_mtime_ns:groups[features]=x
libcs=sorted(groups.values());assert len(libcs)==2
results=[]
for i,libc in enumerate(libcs):
 obj=a.out/f'rust{i}.o'
 cmd=[str(a.toolchain/'bin/rustc'),'-Z','unstable-options','--target',str(a.target_json),'--crate-type','lib','--emit=obj','--edition=2024',str(a.out/'rust.rs'),'--extern','core='+str(core),'--extern','compiler_builtins='+str(builtins),'--extern','libc='+str(libc),'-o',str(obj)]
 for directory in sorted({x.parent for x in libs}):cmd+=['-L','dependency='+str(directory)]
 subprocess.run(cmd,check=True)
 actual=extract(obj,a.out/f'rust{i}.bin')
 results.append(dict(metadata=str(libc),metadata_sha256=hashlib.sha256(libc.read_bytes()).hexdigest(),facts=actual,matches_sdk=actual==sdk))
matches=all(x['matches_sdk']for x in results)
passed=not matches if a.expect_mismatch else matches
r=dict(passed=passed,negative_regression=a.expect_mismatch,sdk=sdk,rust=results,obsolete_cached_metadata=[str(x)for x in all_libcs if x not in libcs],switch_code_executed=False)
(a.out/'thread_abi_result.json').write_text(json.dumps(r,indent=2)+'\n')
print(json.dumps(r,indent=2));assert passed
