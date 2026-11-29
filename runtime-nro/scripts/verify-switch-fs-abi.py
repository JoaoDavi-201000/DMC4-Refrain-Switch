#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
"""Compare actual built Rust libc layouts with installed SDK C objects.

Cross-compiles constants and SDK byte fixtures; never executes Switch code.
Use --expect-mismatch for the preserved003 build as a negative regression.
"""
from pathlib import Path
import argparse,subprocess,struct,json,hashlib
p=argparse.ArgumentParser()
p.add_argument('--toolchain',type=Path,required=True)
p.add_argument('--cargo-target',type=Path,required=True)
p.add_argument('--target-json',type=Path,required=True)
p.add_argument('--out',type=Path,required=True)
p.add_argument('--expect-mismatch',action='store_true')
args=p.parse_args();args.out.mkdir(parents=True,exist_ok=True)
fields=['ino_t_bytes','dev_t_bytes','dirent_bytes','d_type_offset','d_name_offset','stat_bytes','st_mode_offset','st_size_offset','off_t_bytes','st_nlink_offset','st_uid_offset','st_gid_offset','st_rdev_offset','st_atim_offset','st_mtim_offset','st_ctim_offset','st_blksize_offset','st_blocks_offset','blkcnt_t_bytes','blksize_t_bytes','timespec_bytes','tv_nsec_offset']
c_expr=['sizeof(ino_t)','sizeof(dev_t)','sizeof(struct dirent)','offsetof(struct dirent,d_type)','offsetof(struct dirent,d_name)','sizeof(struct stat)','offsetof(struct stat,st_mode)','offsetof(struct stat,st_size)','sizeof(off_t)']
rs_expr=['size_of::<libc::ino_t>()','size_of::<libc::dev_t>()','size_of::<libc::dirent>()','offset_of!(libc::dirent,d_type)','offset_of!(libc::dirent,d_name)','size_of::<libc::stat>()','offset_of!(libc::stat,st_mode)','offset_of!(libc::stat,st_size)','size_of::<libc::off_t>()']
for field in ['st_nlink','st_uid','st_gid','st_rdev','st_atim','st_mtim','st_ctim','st_blksize','st_blocks']:
    c_expr.append('offsetof(struct stat,'+field+')');rs_expr.append('offset_of!(libc::stat,'+field+')')
c_expr+=['sizeof(blkcnt_t)','sizeof(blksize_t)','sizeof(struct timespec)','offsetof(struct timespec,tv_nsec)']
rs_expr+=['size_of::<libc::blkcnt_t>()','size_of::<libc::blksize_t>()','size_of::<libc::timespec>()','offset_of!(libc::timespec,tv_nsec)']
c='#include <stdint.h>\n#include <stddef.h>\n#include <dirent.h>\n#include <sys/stat.h>\n'
c+='const uint64_t DMC4_FS_ABI[] = {'+','.join(c_expr)+'};\n'
c+='const struct dirent DMC4_DIRENT_FIXTURE = {.d_ino=17,.d_type=DT_REG,.d_name="run-00000000000000000001.log"};\n'
c+='const struct stat DMC4_STAT_FIXTURE = {.st_dev=1,.st_ino=17,.st_mode=S_IFREG|0600,.st_size=160775166,.st_atim={123,456},.st_blksize=4096,.st_blocks=314014};\n'
c+='const struct stat DMC4_DIRECTORY_FIXTURE = {.st_dev=1,.st_ino=17,.st_mode=S_IFDIR|0777,.st_nlink=1};\n'
(args.out/'sdk_fs_abi.c').write_text(c)
subprocess.run(['aarch64-none-elf-gcc','-std=gnu17','-fdata-sections','-c',str(args.out/'sdk_fs_abi.c'),'-o',str(args.out/'sdk_fs_abi.o')],check=True)
def extract(obj,symbol,name):
    dest=args.out/name
    subprocess.run(['aarch64-none-elf-objcopy','--dump-section','.rodata.'+symbol+'='+str(dest),str(obj)],check=True)
    return dest.read_bytes()
sdk=dict(zip(fields,struct.unpack('<'+str(len(fields))+'Q',extract(args.out/'sdk_fs_abi.o','DMC4_FS_ABI','sdk_fs_abi.bin'))))
entry=extract(args.out/'sdk_fs_abi.o','DMC4_DIRENT_FIXTURE','sdk_dirent.bin')
status=extract(args.out/'sdk_fs_abi.o','DMC4_STAT_FIXTURE','sdk_stat.bin')
directory_status=extract(args.out/'sdk_fs_abi.o','DMC4_DIRECTORY_FIXTURE','sdk_directory.bin')
rs='#![no_std]\n#![feature(rustc_private)]\nextern crate libc;\nuse core::mem::{size_of,offset_of};\n#[unsafe(no_mangle)]\npub static DMC4_FS_ABI: [u64;'+str(len(fields))+'] = ['+','.join(x+' as u64' for x in rs_expr)+'];\n'
(args.out/'rust_fs_abi.rs').write_text(rs)
libs=sorted(args.cargo_target.rglob('*.rmeta'))
core=next(x for x in libs if x.name.startswith('libcore-'))
builtins=next(x for x in libs if x.name.startswith('libcompiler_builtins-'))
all_libcs=[x for x in libs if x.name.startswith('liblibc-')];assert all_libcs
# Preserve the copied009 cache; select the current build for each libc feature
# variant. Old cached metadata refers to std artifacts replaced by010.
groups={}
for x in all_libcs:
    fingerprint=x.parent.parent/'fingerprint/lib-libc.json'
    # Historical Cargo cache formats (e.g. the003 negative fixture) have no
    # per-output fingerprint here; retain their original exhaustive checking.
    features=json.loads(fingerprint.read_text())['features']if fingerprint.exists()else x.name
    if features not in groups or x.stat().st_mtime_ns>groups[features].stat().st_mtime_ns:groups[features]=x
libcs=sorted(groups.values())
results=[]
for i,libc in enumerate(libcs):
    obj=args.out/f'rust_fs_abi_{i}.o'
    cmd=[str(args.toolchain/'bin/rustc'),'-Z','unstable-options','--target',str(args.target_json),'--crate-type','lib','--emit=obj','--edition=2024',str(args.out/'rust_fs_abi.rs'),'--extern','core='+str(core),'--extern','compiler_builtins='+str(builtins),'--extern','libc='+str(libc),'-o',str(obj)]
    for directory in sorted({x.parent for x in libs}):cmd+=['-L','dependency='+str(directory)]
    subprocess.run(cmd,check=True)
    actual=dict(zip(fields,struct.unpack('<'+str(len(fields))+'Q',extract(obj,'DMC4_FS_ABI',f'rust_fs_abi_{i}.bin'))))
    name=entry[actual['d_name_offset']:].split(b'\0',1)[0].decode('ascii')
    kind=entry[actual['d_type_offset']]
    mode=int.from_bytes(status[actual['st_mode_offset']:actual['st_mode_offset']+4],'little')
    size=int.from_bytes(status[actual['st_size_offset']:actual['st_size_offset']+8],'little')
    directory_mode=int.from_bytes(directory_status[actual['st_mode_offset']:actual['st_mode_offset']+4],'little')
    directory_recognized=directory_mode&0o170000==0o040000
    fixture_ok=name=='run-00000000000000000001.log' and kind==8 and mode&0o170000==0o100000 and size==160775166 and directory_recognized
    results.append({'metadata':str(libc),'metadata_sha256':hashlib.sha256(libc.read_bytes()).hexdigest(),'facts':actual,'matches_sdk':actual==sdk,'decoded_existing_run_name':name,'decoded_file_type':kind,'decoded_regular_file_mode':mode,'decoded_ipa_size':size,'decoded_directory_mode':directory_mode,'existing_log_directory_recognized':directory_recognized,'sdk_fixtures_correct':fixture_ok})
matches=all(x['matches_sdk'] and x['sdk_fixtures_correct'] for x in results)
passed=not matches if args.expect_mismatch else matches
record={'passed':passed,'negative_regression':args.expect_mismatch,'sdk':sdk,'rust':results,'obsolete_cached_metadata':[str(x)for x in all_libcs if x not in libcs],'switch_code_executed':False}
(args.out/'filesystem_abi_result.json').write_text(json.dumps(record,indent=2)+'\n')
print(json.dumps(record,indent=2));assert passed
