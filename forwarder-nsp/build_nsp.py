# SPDX-License-Identifier: GPL-3.0-only
"""Deterministic homebrew NSP. Format routines adapted from Sphaira owo.cpp.
Only a locally supplied NCA header key is consumed. No game/console data bundled.
See upstream/ and LICENSE_PACKER_GPL3.txt. All filesystem sections are plaintext,
matching Sphaira's source-built forwarder; the NCA header uses AES-XTS.
"""
from pathlib import Path
import argparse,struct,hashlib,json
from cryptography.hazmat.primitives.ciphers import Cipher,algorithms,modes
EMPTY=0xffffffff
BLOCK=0x4000
sha=lambda b:hashlib.sha256(b).digest()
def pad(b,n):return b+b'\0'*(-len(b)%n)
def pfs(entries):
    names=b'';records=b'';offset=0
    for name,data in entries:
        encoded=name.encode()+b'\0';records+=struct.pack('<QQII',offset,len(data),len(names),0);names+=encoded;offset+=len(data)
    names=pad(names,32)
    return struct.pack('<4sIII',b'PFS0',len(entries),len(names),0)+records+names+b''.join(data for _,data in entries)
def path_hash(parent,name):
    value=parent^123456789
    for byte in name:value=(((value>>5)|(value<<27))^byte)&0xffffffff
    return value
def romfs(entries):
    # A single root directory and exact named files only. No recursive/user data.
    entries=sorted(entries);payload=b'';records=[];offset=0
    for name,data in entries:
        assert '/'not in name and name not in['.','..']
        payload=pad(payload,16);records.append((name.encode(),len(payload),len(data),offset));payload+=data;offset+=32+((len(name.encode())+3)//4*4)
    buckets=max(3,len(entries)|1)
    while buckets%2==0 or buckets%3==0 or buckets%5==0 or buckets%7==0 or buckets%11==0 or buckets%13==0 or buckets%17==0:
        if buckets==3:break
        buckets+=2
    hashes=[EMPTY]*buckets;table=b''
    for i,(name,off,size,entry)in enumerate(records):
        bucket=path_hash(0,name)%buckets;next_hash=hashes[bucket];hashes[bucket]=entry
        sibling=records[i+1][3]if i+1<len(records)else EMPTY
        table+=struct.pack('<IIQQII',0,sibling,off,size,next_hash,len(name))+pad(name,4)
    root_hash=[EMPTY]*3;root_hash[path_hash(0,b'')%3]=0
    dirs=struct.pack('<IIIIII',0,EMPTY,EMPTY,0 if entries else EMPTY,EMPTY,0)
    payload=pad(payload,4);dh=0x200+len(payload);dt=dh+12;fh=dt+len(dirs);ft=fh+buckets*4
    header=struct.pack('<10Q',80,dh,12,dt,len(dirs),fh,buckets*4,ft,len(table),0x200)
    return header+b'\0'*(0x200-len(header))+payload+struct.pack('<3I',*root_hash)+dirs+struct.pack('<'+'I'*buckets,*hashes)+table
def xts(header,key,encrypt=True):
    assert len(key)==32 and len(header)==0xc00
    out=b''
    for sector in range(6):
        # libnx aes128XtsContextResetSector(..., true) uses big-endian sector IDs.
        cipher=Cipher(algorithms.AES(key),modes.XTS(sector.to_bytes(16,'big')))
        context=cipher.encryptor()if encrypt else cipher.decryptor()
        out+=context.update(header[sector*512:(sector+1)*512])+context.finalize()
    return out
class Nca:
    def __init__(self,title_id,content_type):
        self.header=bytearray(0xc00);self.body=b'';self.index=0
        self.header[0x200:0x208]=struct.pack('<4sBBBB',b'NCA3',0,content_type,0,0)
        struct.pack_into('<Q',self.header,0x210,title_id);struct.pack_into('<I',self.header,0x21c,0x000c1100)
    def section(self,data,fs):
        i=self.index;start=0xc00+len(self.body);data=pad(data,512);end=start+len(data)
        struct.pack_into('<IIII',self.header,0x240+i*16,start//512,end//512,1,0)
        self.header[0x400+i*512:0x600+i*512]=fs
        self.header[0x280+i*32:0x2a0+i*32]=sha(fs);self.body+=data;self.index+=1
    def pfs(self,entries,block_size):
        data=pfs(entries);hashes=b''.join(sha(data[i:i+block_size])for i in range(0,len(data),block_size));offset=len(pad(hashes,512))
        fs=bytearray(512);struct.pack_into('<HBBBB',fs,0,2,1,2,1,0);fs[8:40]=sha(hashes)
        struct.pack_into('<IIQQQQ',fs,40,block_size,2,0,len(hashes),offset,len(data));self.section(pad(hashes,512)+data,fs)
    def romfs(self,entries):
        raw=romfs(entries);levels=[pad(raw,BLOCK)]
        for _ in range(5):levels.insert(0,pad(b''.join(sha(levels[0][i:i+BLOCK])for i in range(0,len(levels[0]),BLOCK)),BLOCK))
        fs=bytearray(512);struct.pack_into('<HBBBB',fs,0,2,0,3,1,0);struct.pack_into('<4sIII',fs,8,b'IVFC',0x20000,32,7)
        offset=0
        for i,level in enumerate(levels):
            struct.pack_into('<QQII',fs,24+i*24,offset,len(raw)if i==5 else len(level),14,0);offset+=len(level)
        fs[0xc8:0xe8]=sha(levels[0]);self.section(b''.join(levels),fs)
    def finish(self,key):
        struct.pack_into('<Q',self.header,0x208,len(self.body)+0xc00)
        return xts(self.header,key)+self.body
def cnmt(tid,contents):
    header=bytearray(32);struct.pack_into('<QIBBHHHBBBBI',header,0,tid,0,0x80,0,16,len(contents),0,0,5,0,0,0)
    extended=struct.pack('<QII',tid|0x800,0,0)
    rows=b''
    for kind,data in contents:
        h=sha(data);rows+=h+h[:16]+len(data).to_bytes(6,'little')+bytes([kind,0])
    raw=header+extended+rows;return raw+sha(raw)
def header_key(path):
    # Read one necessary key only; never emit it or any other key to stdout.
    for line in Path(path).read_text().splitlines():
        lhs,sep,rhs=line.partition('=')
        if sep and lhs.strip()=='header_key':
            key=bytes.fromhex(rhs.strip());assert len(key)==32;return key
    raise ValueError('Local keys file has no valid header_key')
def main():
    a=argparse.ArgumentParser();a.add_argument('--build-dir',required=True,type=Path);a.add_argument('--keys',required=True,type=Path);a.add_argument('--output',required=True,type=Path);args=a.parse_args()
    root=Path(__file__).resolve().parent;cfg=json.loads((root/'release.json').read_text());tid=int(cfg['title_id'],16);key=header_key(args.keys)
    exefs=[(p.name,p.read_bytes())for p in sorted((args.build_dir/'exefs').iterdir())if p.is_file()];assert set(n for n,_ in exefs)=={'main','main.npdm'}
    nacp=bytearray((args.build_dir/'control/control.nacp').read_bytes());assert len(nacp)==0x4000
    nacp[0x3025]=1;nacp[0x3026]=0;nacp[0x3027]=1
    nacp[0x3060:0x3070]=cfg['display_version'].encode().ljust(16,b'\0')
    for offset in[0x3080,0x3088,0x3090,0x3098,0x3148,0x3150,0x3158,0x3160]:struct.pack_into('<Q',nacp,offset,0)
    for offset in[0x3038,0x3078,0x30f8]:struct.pack_into('<Q',nacp,offset,tid)
    struct.pack_into('<Q',nacp,0x3070,tid^0x1000)
    program=Nca(tid,0);program.pfs(exefs,0x10000);program.romfs([('nextArgv',cfg['nro_target'].encode()),('nextNroPath',cfg['nro_target'].encode())]);program=program.finish(key)
    control=Nca(tid,2);control.romfs([('control.nacp',bytes(nacp)),('icon_AmericanEnglish.dat',(root/'../runtime-nro/switch/assets/icon.jpg').read_bytes())]);control=control.finish(key)
    metadata=Nca(tid,1);metadata.pfs([(f'Application_{tid:016X}.cnmt',cnmt(tid,[(1,program),(3,control)]))],0x1000);metadata=metadata.finish(key)
    entries=[(sha(program)[:16].hex()+'.nca',program),(sha(control)[:16].hex()+'.nca',control),(sha(metadata)[:16].hex()+'.cnmt.nca',metadata)]
    output=pfs(entries);args.output.parent.mkdir(parents=True,exist_ok=True);args.output.write_bytes(output)
    print(json.dumps(dict(file=args.output.name,size=len(output),sha256=sha(output).hex(),content_names=[n for n,_ in entries],title_id=cfg['title_id'],version=cfg['display_version'],private_keys_packaged=False)))
if __name__=='__main__':main()
