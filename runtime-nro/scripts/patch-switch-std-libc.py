#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
"""Use the shipped SDK-compatible libc only inside an isolated std toolchain."""
from pathlib import Path
import sys
manifest=Path(sys.argv[1]);vendor=Path(sys.argv[2]).resolve()
assert (vendor/'Cargo.toml').is_file()
text=manifest.read_text()
needle='libc = { version = "0.2.189",'
patched='libc = { path = "'+vendor.as_posix()+'", version = "0.2.189",'
if needle in text:
    assert text.count(needle)==1
    manifest.write_text(text.replace(needle,patched))
else:
    assert patched in text, 'Unexpected std libc declaration; refuse blind rewrite'
workspace=manifest.parent.parent/'Cargo.toml'
text=workspace.read_text()
entry='libc = { path = "'+vendor.as_posix()+'" }'
if entry not in text:
    assert text.count('[patch.crates-io]')==1
    workspace.write_text(text.replace('[patch.crates-io]', '[patch.crates-io]\n'+entry))
