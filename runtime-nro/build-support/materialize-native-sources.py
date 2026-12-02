# SPDX-License-Identifier: MPL-2.0
"""Verify and extract the exact native source archives to a fresh work directory."""
from pathlib import Path
import sys,json,hashlib,tarfile
support=Path(__file__).resolve().parent
root=support.parent.parent
out=Path(sys.argv[1]).resolve()
index=json.loads((support/'packed-native-sources.json').read_text())
for name,rec in index.items():
    archive=root/'third-party-source'/rec['archive']
    with archive.open('rb') as stream:
        assert hashlib.file_digest(stream,'sha256').hexdigest()==rec['sha256'],archive
    assert not (out/name).exists(),name
    with tarfile.open(archive) as tar:
        members=tar.getmembers()
        assert all((m.isfile() or m.isdir()) and m.name.split('/')[0]==name and '..' not in Path(m.name).parts for m in members)
        actual={m.name.split('/',1)[1]:hashlib.sha256(tar.extractfile(m).read()).hexdigest() for m in members if m.isfile()}
        assert actual==rec['files'],name
        tar.extractall(out,filter='data')
    assert {p.relative_to(out/name).as_posix():hashlib.sha256(p.read_bytes()).hexdigest() for p in (out/name).rglob('*') if p.is_file()}==rec['files']
    print('Verified native source:',name,len(actual))
