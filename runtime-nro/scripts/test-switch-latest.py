# SPDX-License-Identifier: MPL-2.0
# Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
from pathlib import Path
import subprocess,json,shutil
import argparse
p=argparse.ArgumentParser();p.add_argument('--work',required=True,type=Path);a=p.parse_args();source=Path(__file__).resolve().parent.parent;b=a.work.resolve();b.mkdir(parents=True,exist_ok=True);root=b/'latest100-fixture'
if root.exists():shutil.rmtree(root)
(root/'logs').mkdir(parents=True)
subprocess.run(['gcc','-std=gnu17','-O2','-D'+f'DMC4_LOG_ROOT="{root}"',str(source/'scripts/test-switch-early-log.c'),str(source/'src/switch_early_log.c'),'-o',str(b/'latest100-driver')],check=True)
logs=root/'logs';outside=root/'outside.log';outside.write_bytes(b'outside preserved')
for name in ['run-00000000000000000031.log','startup-010r2-001.log','hang-010r2.log']:(logs/name).write_bytes(b'legacy')
(logs/'user-note.log').write_bytes(b'user');(logs/'run-31.log').write_bytes(b'unknown');(logs/'last_run.log').write_bytes(b'preserved unknown')
(logs/'startup-010r2-002.log').mkdir();(logs/'startup-010r2-002.log/keep.txt').write_bytes(b'keep')
(logs/'run-00000000000000000032.log').symlink_to(outside)
exe=str(b/'latest100-driver');subprocess.run([exe,'R00_FIRST_SESSION'],check=True)
first=(logs/'latest.log').read_bytes();assert first.startswith(b'R00_FIRST_SESSION\nR01_RUST_APPEND');assert b'R_FATAL'in first and b'HANG100'in first and len(first)<=1024*1024
assert not(logs/'startup-010r2-001.log').exists();assert(logs/'startup-010r2-002.log/keep.txt').read_bytes()==b'keep';assert(logs/'run-00000000000000000032.log').is_symlink();assert outside.read_bytes()==b'outside preserved'
for name in ['user-note.log','run-31.log','last_run.log']:assert(logs/name).exists()
subprocess.run([exe,'R00_SECOND_SESSION'],check=True);second=(logs/'latest.log').read_bytes();assert b'FIRST_SESSION'not in second and second.startswith(b'R00_SECOND_SESSION');assert len(second)<=1024*1024
# A symlink to another log directory is never followed or cleaned.
shutil.rmtree(logs);(root/'external-logs').mkdir();(root/'external-logs/run-00000000000000000031.log').write_bytes(b'keep');logs.symlink_to(root/'external-logs',target_is_directory=True)
r=subprocess.run([exe,'R00_REJECT_DIRECTORY'],capture_output=True);assert r.returncode!=0;assert(root/'external-logs/run-00000000000000000031.log').read_bytes()==b'keep'
record=dict(passed=True,tests=8,early_reset=True,rust_append=True,watchdog_independent_same_file=True,durable_critical=True,cap=1024*1024,safe_regular_only_cleanup=True,unknown_preserved=True,symlink_directory_rejected=True)
(b/'latest100-result.json').write_text(json.dumps(record,indent=2)+'\n');print(json.dumps(record))
