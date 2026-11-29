# SPDX-License-Identifier: MPL-2.0
# Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
"""Copy an installed rust-src compiler into an owned sysroot. No shared edits.
Use the exact compiler revision in SOURCE_REVISION.json. Destination must be new.
"""
from pathlib import Path
import argparse, shutil, subprocess, json
p=argparse.ArgumentParser();p.add_argument('--installed',required=True,type=Path);p.add_argument('--destination',required=True,type=Path);a=p.parse_args()
source=a.installed.resolve();destination=a.destination.resolve()
assert source.is_dir()and not destination.exists()and source!=destination
assert (source/'lib/rustlib/src/rust/library/std/Cargo.toml').is_file(),'Install matching rust-src first'
shutil.copytree(source,destination,symlinks=False)
compiler=destination/'bin/rustc';real=compiler.with_name('rustc-real');compiler.rename(real)
compiler.write_text('#!/usr/bin/env python3\nimport os,sys\nfrom pathlib import Path\nroot=Path(__file__).resolve().parent.parent\nargs=sys.argv[1:]\nif not any(a=="--sysroot" or a.startswith("--sysroot=")for a in args):args=["--sysroot",str(root)]+args\nos.execv(str(root/"bin/rustc-real"),[str(root/"bin/rustc-real")]+args)\n');compiler.chmod(0o755)
assert subprocess.check_output([str(compiler),'--print','sysroot'],text=True).strip()==str(destination)
print(json.dumps(dict(passed=True,owned_sysroot=str(destination),shared_source_modified=False)))
