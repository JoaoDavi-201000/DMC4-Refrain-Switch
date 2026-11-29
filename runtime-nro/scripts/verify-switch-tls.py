# SPDX-License-Identifier: MPL-2.0
# Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
"""Reject the Candidate001 TLS ABI regression in a real AArch64 ELF.
Uses only Python stdlib; scan executable sections on instruction boundaries.
"""
import json, struct, sys
from pathlib import Path

path = Path(sys.argv[1])
data = path.read_bytes()
assert data[:6] == b'\x7fELF\x02\x01', 'Expected ELF64 little endian'
assert struct.unpack_from('<H', data, 18)[0] == 183, 'Expected AArch64'
shoff = struct.unpack_from('<Q', data, 40)[0]
shentsize, shnum, shstrndx = struct.unpack_from('<HHH', data, 58)
sections = [struct.unpack_from('<IIQQQQIIQQ', data, shoff+i*shentsize) for i in range(shnum)]
names = sections[shstrndx]
strings = data[names[4]:names[4]+names[5]]
violations = []
checked = 0
tls_sections = []
for section in sections:
    name = strings[section[0]:].split(b'\0',1)[0].decode('ascii',errors='replace')
    if name in ('.tdata','.tbss') and section[5]:
        tls_sections.append({'section':name,'bytes':section[5]})
    if not section[2] & 4: continue # SHF_EXECINSTR
    assert section[4]+section[5] <= len(data)
    for offset in range(0,section[5]-3,4):
        instruction = struct.unpack_from('<I',data,section[4]+offset)[0]
        if instruction & 0xffffffe0 in (0xd53bd040, 0xd51bd040):
            violations.append({'section':name,'address':hex(section[3]+offset),'reason':'direct TPIDR_EL0 access'})
        checked += 1

# libnx legitimately initializes ELF TLS for its SDK libraries and exposes it
# through __aarch64_read_tp (TPIDRRO_EL0 + ThreadVars::tls_tp). Reject unknown
# storage owners and validate that helper; do not remove valid SDK TLS.
allowed_tls = {
    '_ZN12_GLOBAL__N_1L12LocalContextE', '__tls_guard', 'g_fsPriority',
    'fsdev_last_result', 'g_resolverResult', 'g_resolverCancelHandle',
    'g_resolverDisableServiceDiscovery', 'buf.0', '_egl_TLS', '_TLS_MODULE_BASE_',
    'g_bsdErrno', '__nx_dev_path_buf', 'g_bsdResult', '_glapi_tls_Dispatch',
    '_glapi_tls_Context',
}
tls_symbols = []
helper = None
for section in sections:
    if section[1] != 2: continue
    string_section = sections[section[6]]
    table = data[string_section[4]:string_section[4]+string_section[5]]
    for offset in range(section[4],section[4]+section[5],section[9]):
        name,info,other,index,value,size = struct.unpack_from('<IBBHQQ',data,offset)
        name = table[name:table.find(b'\0',name)].decode('utf-8',errors='replace')
        if name == '__aarch64_read_tp' and index:
            owner = sections[index]
            code_offset = owner[4]+value-owner[3]
            helper = list(struct.unpack_from('<III',data,code_offset))
        if info & 15 == 6 and not name.startswith('$d'):
            tls_symbols.append(name)
            if name not in allowed_tls:
                violations.append({'symbol':name,'reason':'unreviewed ELF TLS owner'})
helper_valid = helper == [0xd53bd060, 0xf940fc00, 0xd65f03c0]
if not helper_valid:
    violations.append({'reason':'libnx software thread-pointer helper missing or changed','instructions':helper})
result={'elf':str(path),'instructions_scanned':checked,'sdk_tls_sections':tls_sections,
        'reviewed_tls_symbols':tls_symbols,'libnx_helper_valid':helper_valid,
        'violations':violations,'passed':not violations}
print(json.dumps(result,indent=2))
if violations: raise SystemExit(1)
