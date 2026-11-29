# SPDX-License-Identifier: MPL-2.0
# Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
"""Negative cases for the actual public validator. No source or console mutation.
The minimal fixtures intentionally stop before correspondence checks; the full
positive source/ZIP validation is performed separately on the real release.
"""
from pathlib import Path
import argparse, importlib.util, json, tempfile
p=argparse.ArgumentParser();p.add_argument('--work',required=True,type=Path);a=p.parse_args();a.work.mkdir(parents=True,exist_ok=True)
root=Path(__file__).resolve().parent.parent
spec=importlib.util.spec_from_file_location('compliance',Path(__file__).with_name('validate-public-compliance.py'));module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
def fixture(folder):
    names=list(module.ROOT_DOCS)+['forwarder-nsp/build_nsp.py','forwarder-nsp/LICENSE_LOADER_ISC.md','forwarder-nsp/source/main.c','forwarder-nsp/source/trampoline.s','runtime-nro/switch/assets/icon.jpg']+['forwarder-nsp/'+x for x in ['verify_nsp.py','test_package.py','test_hidden_entry.py']]
    for name in names:
        q=folder/name;q.parent.mkdir(parents=True,exist_ok=True);q.write_bytes((root/name).read_bytes())
cases=[]
for name in ['missing_legal','packer_wrong_grant','private_key','icon_changed','private_path']:
    with tempfile.TemporaryDirectory(dir=a.work)as tmp:
        d=Path(tmp);fixture(d)
        if name=='missing_legal':(d/'LICENSE.md').unlink()
        elif name=='packer_wrong_grant':(d/'forwarder-nsp/build_nsp.py').write_text('# SPDX-License-Identifier: GPL-3.0-or-later\n')
        elif name=='private_key':(d/'prod.keys').write_text('synthetic fixture; no real key')
        elif name=='icon_changed':(d/'runtime-nro/switch/assets/icon.jpg').write_bytes(b'invalid fixture icon')
        else:(d/'README.md').write_bytes((d/'README.md').read_bytes()+b'\n'+module.PRIVATE_MARKERS[0]+b'fixture')
        try:module.validate(d)
        except AssertionError as error:cases.append(dict(case=name,rejected=True,reason=str(error)))
        else:raise AssertionError('Negative case accepted: '+name)
result=dict(passed=True,negative_cases_rejected=len(cases),cases=cases,real_keys_used=False,source_mutated=False)
(a.work/'result.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(result))
