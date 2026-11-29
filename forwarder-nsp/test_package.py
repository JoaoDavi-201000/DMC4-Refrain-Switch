# SPDX-License-Identifier: GPL-3.0-or-later
"""Synthetic-only package regression. Output must be private test storage.

No real keys, games, saves or accounts are needed. This fixture is deliberately
not installable. The final release still needs the user's local header_key.
"""
import argparse, json, subprocess, sys, hashlib
from pathlib import Path
import verify_nsp

def main():
    p=argparse.ArgumentParser();p.add_argument('--build-dir',required=True,type=Path);p.add_argument('--work',required=True,type=Path);a=p.parse_args()
    root=Path(__file__).resolve().parent;work=a.work.resolve();work.mkdir(parents=True,exist_ok=True)
    key=bytes(range(32));keyfile=work/'synthetic.keys';keyfile.write_text('header_key = '+key.hex()+'\n')
    files=[]
    for n in range(2):
        out=work/f'SYNTHETIC_NOT_INSTALLABLE_{n}.nsp'
        subprocess.run([sys.executable,str(root/'build_nsp.py'),'--build-dir',str(a.build_dir),'--keys',str(keyfile),'--output',str(out)],check=True,capture_output=True)
        files.append(out)
    assert files[0].read_bytes()==files[1].read_bytes()
    icon=(root/'../runtime-nro/switch/assets/icon.jpg').read_bytes()
    result=verify_nsp.verify(files[0],key,icon)
    outer=verify_nsp.parse_pfs(files[0].read_bytes());negatives=0
    for raw in outer.values():
        modified=bytearray(raw);modified[0xc00]^=1
        try: verify_nsp.parse_nca(bytes(modified),key)
        except (AssertionError,ValueError): negatives+=1
        else: raise AssertionError('corrupted NCA section accepted')
    try: verify_nsp.decrypt_header(next(iter(outer.values())),bytes(range(32,64)))
    except (AssertionError,ValueError): negatives+=1
    else: raise AssertionError('wrong header key accepted')
    assert negatives==4
    result.update(synthetic_only=True,installable=False,deterministic_two_builds=True,negative_cases_rejected=negatives,tests=6)
    (work/'package_test_result.json').write_text(json.dumps(result,indent=2)+'\n',encoding='utf-8')
    print(json.dumps(result))
if __name__=='__main__':main()
