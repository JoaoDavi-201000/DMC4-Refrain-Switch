# SPDX-License-Identifier: MPL-2.0
# Nintendo Switch port-specific contributions by JJ(João).
"""Bounded public-tree/ZIP validator. Reads files only; never accesses a console.

The retained icon is a declared rights warning, not a software-license failure.
Correspondence hashes establish identity; they do not establish artwork rights.
"""
from pathlib import Path, PurePosixPath
import argparse, hashlib, json, re, tarfile, zipfile, posixpath, tomllib

ICON_SHA='678f20b0241929c7ac74f7c7f80f4b81293bc85937273c7981cea1ba1c9d293d'
ROOT_DOCS=('LICENSE.md','PORT_NOTICE.md','THIRD_PARTY_NOTICES.md','README.md','.gitignore','PATCHES.md','BUILD_README.md')
PRIVATE_MARKERS=(b'/mnt/' + b'n/Work/', b'C:\\Users\\' + b'perei', b'N:' + b'\\Work\\')
def digest(data):return hashlib.sha256(data).hexdigest()
def forbidden_path(name,nested=False):
    p=PurePosixPath(name);low=[x.lower()for x in p.parts]
    if p.is_absolute()or '..'in p.parts or '\\'in name:return True
    if p.suffix.lower()in {'.ipa','.nro','.nsp','.keys','.pyc'}:return True
    banned={'.git','__pycache__','saves','mtp-evidence','fatal_reports','crash_reports'}
    if not nested:
        banned.update({'target','.build','posix_sqlite'})
        if p.suffix.lower()=='.log'or p.name=='touchHLE_log.txt':return True
    if any(x in banned for x in low):return True
    return bool(re.fullmatch(r'(startup-.*|run-.*|hang-.*)\.log',p.name,re.I))
def inspect_archive(path):
    with tarfile.open(path)as archive:
        for member in archive.getmembers():
            assert not forbidden_path(member.name,nested=True),('Forbidden nested member',member.name)
            if member.issym()or member.islnk():
                target=PurePosixPath(member.linkname)
                resolved=PurePosixPath(posixpath.normpath(str(PurePosixPath(member.name).parent/target)if member.issym()else str(target)))
                assert not target.is_absolute()and resolved.parts and resolved.parts[0]==PurePosixPath(member.name).parts[0]and '..'not in resolved.parts,member.name
            if member.isfile()and member.size<8*1024*1024:
                raw=archive.extractfile(member).read()
                assert not any(marker in raw for marker in PRIVATE_MARKERS),('Private path',member.name)
def validate(root, website=None, source_zip=None):
    root=Path(root).resolve();files={p.relative_to(root).as_posix():p for p in root.rglob('*')if p.is_file()and '__pycache__'not in p.parts}
    for name in ROOT_DOCS:assert name in files,('Missing root file',name)
    legal=files['LICENSE.md'].read_text(encoding='utf-8')
    for term in ['component-based / multi-license','MPL-2.0','GPL-3.0-or-later','GPL-3.0-only','ISC','WARN_ICON_RIGHTS_UNRESOLVED','UNRESOLVED / USER_ACCEPTED_RISK']:assert term in legal,term
    assert files['forwarder-nsp/build_nsp.py'].read_text().splitlines()[0]=='# SPDX-License-Identifier: GPL-3.0-only'
    for name in ['verify_nsp.py','test_package.py','test_hidden_entry.py']:
        assert files['forwarder-nsp/'+name].read_text().splitlines()[0]=='# SPDX-License-Identifier: GPL-3.0-or-later'
    loader_notice=files['forwarder-nsp/LICENSE_LOADER_ISC.md'].read_text()
    assert 'Permission to use' in loader_notice and 'Copyright 2017-2018 nx-hbloader Authors' in loader_notice
    for name in ['main.c','trampoline.s']:assert 'forwarder-nsp/source/'+name in files
    assert digest(files['runtime-nro/switch/assets/icon.jpg'].read_bytes())==ICON_SHA
    for name in ['PORT_NOTICE.md','THIRD_PARTY_NOTICES.md','README.md']:assert 'WARN_ICON_RIGHTS_UNRESOLVED'in files[name].read_text(encoding='utf-8')
    for name,path in files.items():
        assert not forbidden_path(name),('Forbidden public file',name)
        raw=path.read_bytes()
        if path.suffix not in {'.crate','.gz','.tar','.xz'}:
            assert not any(marker in raw for marker in PRIVATE_MARKERS),('Private path',name)
    crates=json.loads(files['provenance/RUST_DEPENDENCIES.json'].read_text());assert crates['passed']and crates['locked_registry_crates']==131 and not crates['missing']
    sources=json.loads(files['provenance/CORRESPONDING_THIRD_PARTY_SOURCE.json'].read_text());assert sources['passed']and sources['rust_crates']==131
    lock=tomllib.loads(files['runtime-nro/Cargo.switch.lock'].read_text())
    registry={(x['name'],x['version']):x['checksum']for x in lock['package']if x.get('source','').startswith('registry+')}
    bundled={(x['crate'],x['version']):x['sha256']for x in sources['sources']if 'crate'in x}
    assert registry==bundled and len(registry)==131,'Locked Rust source closure differs'
    assert len(crates['git_crates'])==2 and sources['git_crates']==2
    linked=json.loads(files['provenance/LINKED_ARCHIVES.json'].read_text());assert linked['passed']and len(linked['archives_and_crt_objects'])==18
    for record in sources['sources']:
        path=files[record['path']];assert digest(path.read_bytes())==record['sha256'],record['path'];inspect_archive(path)
    for record in json.loads(files['provenance/SDK_SOURCE_PATCHES.json'].read_text())['files']:
        assert digest(files[record['path']].read_bytes())==record['sha256'],record['path']
        if files[record['path']].suffix=='.gz':inspect_archive(files[record['path']])
    for record in json.loads(files['provenance/COMPILER_RUNTIME_SOURCES.json'].read_text())['sources']:
        assert digest(files[record['path']].read_bytes())==record['sha256'],record['path']
        if files[record['path']].suffix in {'.gz','.xz','.tar'}:inspect_archive(files[record['path']])
    inventory=json.loads(files['provenance/UPSTREAM_NOTICE_PRESERVATION.json'].read_text())
    packed=json.loads(files['runtime-nro/build-support/packed-native-sources.json'].read_text())
    packed_hashes={}
    for component,record in packed.items():
        archive=files['third-party-source/'+record['archive']]
        assert digest(archive.read_bytes())==record['sha256'],component
        with tarfile.open(archive) as t:
            got={m.name.split('/',1)[1]:digest(t.extractfile(m).read()) for m in t.getmembers() if m.isfile()}
        assert got==record['files'],component
        for name,value in got.items():
            packed_hashes['runtime-nro/build-support/native-sources/'+component+'/'+name]=value
    for name,expected in inventory['unchanged_notices'].items():
        actual=digest(files[name].read_bytes()) if name in files else packed_hashes.get(name)
        assert actual==expected,('Upstream notice changed',name)
    if website:assert Path(website).read_bytes()==files['LICENSE.md'].read_bytes(),'Website LICENSE differs'
    if source_zip:
        with zipfile.ZipFile(source_zip)as archive:
            assert archive.testzip()is None
            names=archive.namelist();assert len(names)==len(set(names))
            assert all(not forbidden_path(n)for n in names)
            assert set(names)==set(files),'ZIP tree differs from validated source'
            for name,path in files.items():assert digest(archive.read(name))==digest(path.read_bytes()),name
    release=json.loads(files['RELEASE_BUILD.json'].read_text(encoding='utf-8'))
    hardware=release.get('hardware_validation',{})
    assert release['visible_version']=='1.0.0' and hardware.get('status')=='VALIDATED_BY_DEVELOPER'
    assert hardware.get('nro_sha256')==release['nro']['sha256'] and hardware.get('nsp_sha256')==release['nsp']['sha256']
    assert release['nsp_status']=='INCLUDED_OWNER_VALIDATED'
    return dict(passed=True,files=len(files),upstream_notice_files=len(inventory['unchanged_notices']),rust_registry_sources=131,license_files=sum(n.startswith('LICENSES/')for n in files),website_license_identical=bool(website),source_zip_verified=bool(source_zip),warnings=['WARN_ICON_RIGHTS_UNRESOLVED'],icon_rights_status='UNRESOLVED / USER_ACCEPTED_RISK',physical_validation=hardware['status'],owner_hardware_operation_reported=True)
def main():
    parser=argparse.ArgumentParser();parser.add_argument('--root',type=Path,default=Path(__file__).resolve().parent.parent);parser.add_argument('--website-license',type=Path);parser.add_argument('--source-zip',type=Path);parser.add_argument('--report',type=Path);args=parser.parse_args()
    result=validate(args.root,args.website_license,args.source_zip)
    if args.report:args.report.write_text(json.dumps(result,indent=2)+'\n')
    print(json.dumps(result))
if __name__=='__main__':main()
