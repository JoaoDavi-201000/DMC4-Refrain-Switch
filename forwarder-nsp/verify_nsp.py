# SPDX-License-Identifier: GPL-3.0-or-later
"""Independent bounded reader for this project's unsigned homebrew NSP format.

Verifies actual NCA headers, every section hash, CNMT, NSO, NPDM, NACP and
RomFS file allowlists. Does not import the builder. Does not install anything.
Unsigned homebrew needs an appropriate CFW installation route; offline format
validation cannot replace a physical launch test. Keys are never written.
"""
import argparse, hashlib, json, struct
from pathlib import Path
from cryptography.hazmat.primitives.ciphers import Cipher, algorithms, modes

TITLE = 0x0522F0E08930C000
TARGET = b'sdmc:/switch/dmc4-refrain/Devil_May_Cry_4_Refrain.nro'
digest = lambda data: hashlib.sha256(data).digest()

def region(data, offset, size):
    assert 0 <= offset <= len(data) and 0 <= size <= len(data) - offset
    return data[offset:offset + size]

def u32(data, offset): return struct.unpack_from('<I', data, offset)[0]
def u64(data, offset): return struct.unpack_from('<Q', data, offset)[0]

def parse_pfs(data):
    assert data[:4] == b'PFS0'
    count, strings = u32(data, 4), u32(data, 8)
    assert count <= 16 and strings <= 4096
    names = region(data, 16 + count * 24, strings)
    base = 16 + count * 24 + strings
    result, ranges = {}, []
    for index in range(count):
        offset, size, nameoff, reserved = struct.unpack_from('<QQII', data, 16 + index * 24)
        assert reserved == 0 and nameoff < len(names)
        end = names.find(b'\0', nameoff); assert end >= 0
        name = names[nameoff:end].decode('utf-8')
        assert name and '/' not in name and '\\' not in name and name not in result
        result[name] = region(data, base + offset, size)
        ranges.append((base + offset, base + offset + size))
    assert all(a[1] <= b[0] for a, b in zip(sorted(ranges), sorted(ranges)[1:]))
    return result

def parse_romfs(data):
    assert u64(data, 0) == 80
    dh, dhs, dt, dts, fh, fhs, ft, fts, payload = struct.unpack_from('<9Q', data, 8)
    for off, size in [(dh,dhs),(dt,dts),(fh,fhs),(ft,fts)]: region(data,off,size)
    assert dts == 24 and dhs >= 12 and fhs >= 12
    parent, sibling, childdir, fileoff, hashnext, namelen = struct.unpack_from('<6I', data, dt)
    assert parent == 0 and sibling == childdir == 0xffffffff and namelen == 0
    result, visited = {}, set()
    while fileoff != 0xffffffff:
        assert fileoff not in visited and len(visited) < 16; visited.add(fileoff)
        assert fileoff + 32 <= fts
        parent, sibling, off, size, chain, namelen = struct.unpack_from('<IIQQII',data,ft+fileoff)
        assert parent == 0 and 0 < namelen <= 255 and fileoff + 32 + namelen <= fts
        name = region(data,ft+fileoff+32,namelen).decode('utf-8')
        assert '/' not in name and '\\' not in name and name not in result
        assert payload + off + size <= dh
        result[name] = region(data,payload+off,size); fileoff = sibling
    # Verify every entry can also be found through the RomFS hash table.
    for entry in visited:
        name = region(data,ft+entry+32,u32(data,ft+entry+28))
        h = 123456789
        for c in name: h = (((h >> 5) | (h << 27)) ^ c) & 0xffffffff
        pos = u32(data,fh+(h % (fhs//4))*4); chainseen = set()
        while pos != entry:
            assert pos != 0xffffffff and pos not in chainseen and pos in visited
            chainseen.add(pos); pos = u32(data,ft+pos+24)
    return result

def decrypt_header(data, key):
    result = b''
    for sector in range(6):
        cipher = Cipher(algorithms.AES(key),modes.XTS(sector.to_bytes(16,'big'))).decryptor()
        result += cipher.update(region(data,sector*512,512)) + cipher.finalize()
    assert result[0x200:0x204] == b'NCA3'
    return result

def parse_nca(data,key):
    h = decrypt_header(data,key)
    assert u64(h,0x208) == len(data) and u64(h,0x210) == TITLE
    assert h[0x230:0x240] == bytes(16) # no title rights/ticket dependency
    files = []; endprev = 0xc00
    for index in range(4):
        start, end = struct.unpack_from('<II',h,0x240+index*16)
        if not start and not end: continue
        start *= 512; end *= 512
        assert start >= endprev and start < end <= len(data); endprev = end
        section = region(data,start,end-start); fs = region(h,0x400+index*512,512)
        assert digest(fs) == region(h,0x280+index*32,32)
        version, kind, hashkind, encryption = struct.unpack_from('<HBBB',fs)
        assert version == 2 and encryption == 1
        if kind == 1:
            assert hashkind == 2
            blocksize,layers = struct.unpack_from('<II',fs,40); assert layers == 2 and blocksize in (4096,65536)
            ho,hs,po,ps = struct.unpack_from('<4Q',fs,48)
            hashes, body = region(section,ho,hs),region(section,po,ps)
            assert digest(hashes) == fs[8:40]
            expected = b''.join(digest(body[i:i+blocksize]) for i in range(0,len(body),blocksize))
            assert expected == hashes
            files.append(parse_pfs(body))
        else:
            assert kind == 0 and hashkind == 3 and fs[8:12] == b'IVFC'
            assert u32(fs,12) == 0x20000 and u32(fs,16) == 32 and u32(fs,20) == 7
            levels = []
            for n in range(6):
                off,size,shift,reserved = struct.unpack_from('<QQII',fs,24+n*24)
                assert shift == 14 and reserved == 0
                levels.append(region(section,off,size))
                # Read padding from the actual NCA, rather than reconstructing it.
                padded_size=(size+0x3fff)&~0x3fff
                assert not any(region(section,off+size,padded_size-size))
            assert digest(levels[0]) == fs[0xc8:0xe8]
            for upper,lower in zip(levels,levels[1:]):
                padded = lower + bytes(-len(lower)%0x4000)
                hashes = b''.join(digest(padded[i:i+0x4000]) for i in range(0,len(padded),0x4000))
                assert upper[:len(hashes)] == hashes and not any(upper[len(hashes):])
            files.append(parse_romfs(levels[-1]))
    return h[0x205],files

def unlz4(data, expected):
    out = bytearray(); p = 0
    def length(value):
        nonlocal p
        if value == 15:
            while True:
                assert p < len(data); extra = data[p]; p += 1; value += extra
                if extra != 255: break
        return value
    while p < len(data):
        token = data[p]; p += 1
        n = length(token >> 4); out.extend(region(data,p,n)); p += n
        if p == len(data): break
        distance = struct.unpack_from('<H',data,p)[0]; p += 2
        assert 0 < distance <= len(out)
        n = length(token & 15) + 4
        assert len(out)+n <= expected
        for _ in range(n): out.append(out[-distance])
    assert len(out) == expected
    return bytes(out)

def verify_program(files):
    assert set(files) == {'main','main.npdm'}
    nso = files['main']; assert nso[:4] == b'NSO0'
    flags = u32(nso,12); parts=[]
    for n in range(3):
        offset,mem,size = struct.unpack_from('<III',nso,16+n*16)
        compressed = u32(nso,0x60+n*4)
        raw = region(nso,offset,compressed)
        raw = unlz4(raw,size) if flags & (1<<n) else raw
        assert len(raw) == size
        if flags & (1<<(n+3)): assert digest(raw) == region(nso,0xa0+n*32,32)
        parts.append(raw)
    assert b'DMC4R-SW-1.0.0' in b''.join(parts)
    npdm = files['main.npdm']; assert npdm[:4] == b'META'
    aci, acisize, acid, acidsize = struct.unpack_from('<4I',npdm,0x70)
    a = region(npdm,aci,acisize); b = region(npdm,acid,acidsize)
    assert a[:4] == b'ACI0' and u64(a,0x10) == TITLE
    assert b[0x200:0x204] == b'ACID' and u64(b,0x210) == TITLE and u64(b,0x218) == TITLE
    assert npdm[0xc] & 1 # AArch64
    return {'nso_segments_verified':3,'npdm_title_id':f'{TITLE:016X}','aarch64':True}

def verify(path,key,icon):
    data = path.read_bytes(); assert 0 < len(data) < 8*1024*1024
    entries = parse_pfs(data); assert len(entries)==3
    types = {}; byid = {}
    for name,raw in entries.items():
        h = digest(raw); assert name.split('.')[0] == h[:16].hex()
        kind,files = parse_nca(raw,key); assert kind not in types
        types[kind] = files; byid[h[:16]] = (kind,len(raw),h)
    assert set(types) == {0,1,2} and len(types[0])==2 and len(types[1])==len(types[2])==1
    program = verify_program(types[0][0]); assert types[0][1] == {'nextNroPath':TARGET,'nextArgv':TARGET}
    control = types[2][0]; assert set(control)=={'control.nacp','icon_AmericanEnglish.dat'}
    assert control['icon_AmericanEnglish.dat'] == icon
    nacp = control['control.nacp']; assert len(nacp)==0x4000
    for language in range(16):
        title=region(nacp,language*0x300,0x200).split(b'\0')[0]
        assert title in (b'',b'Devil May Cry 4 Refrain')
        publisher=region(nacp,language*0x300+0x200,0x100).split(b'\0')[0]
        assert publisher == ('JJ(João)'.encode('utf-8') if title else b'')
    assert nacp[:0x200].split(b'\0')[0] == b'Devil May Cry 4 Refrain'
    assert nacp[0x3060:0x3070].split(b'\0')[0] == b'1.0.0'
    assert nacp[0x3025]==1 and nacp[0x3026]==0
    for off in (0x3080,0x3088,0x3090,0x3098,0x3148,0x3150,0x3158,0x3160): assert u64(nacp,off)==0
    meta=types[1][0]; assert len(meta)==1
    name,cnmt=next(iter(meta.items())); assert name==f'Application_{TITLE:016X}.cnmt'
    assert u64(cnmt,0)==TITLE and u32(cnmt,8)==0 and cnmt[12]==0x80
    assert struct.unpack_from('<HHH',cnmt,14)==(16,2,0)
    assert len(cnmt)==32+16+2*56+32 and digest(cnmt[:-32])==cnmt[-32:]
    seen=set()
    for n in range(2):
        row=cnmt[48+n*56:104+n*56]; ident=row[32:48]
        kind,size,h=byid[ident]; assert row[:32]==h and int.from_bytes(row[48:54],'little')==size
        assert row[54]=={0:1,2:3}[kind]; seen.add(kind)
    assert seen=={0,2}
    return dict(passed=True,path=str(path),size=len(data),sha256=digest(data).hex(),title='Devil May Cry 4 Refrain',publisher='JJ(João)',title_id=f'{TITLE:016X}',version='1.0.0',startup_user_account=1,user_account_switch_lock=0,nro_target=TARGET.decode(),icon_sha256=digest(icon).hex(),program=program,all_nca_section_hashes_verified=True,no_game_content=True,physical_validation='NOT_RUN',unsigned_homebrew=True)

def main():
    p=argparse.ArgumentParser(); p.add_argument('--nsp',required=True,type=Path); p.add_argument('--keys',required=True,type=Path); p.add_argument('--icon',required=True,type=Path); p.add_argument('--report',required=True,type=Path); a=p.parse_args()
    key=None
    for line in a.keys.read_text().splitlines():
        lhs,sep,rhs=line.partition('=')
        if sep and lhs.strip()=='header_key': key=bytes.fromhex(rhs.strip())
    assert key is not None and len(key)==32
    result=verify(a.nsp,key,a.icon.read_bytes()); a.report.write_text(json.dumps(result,indent=2)+'\n',encoding='utf-8'); print(json.dumps(result))
if __name__=='__main__': main()
