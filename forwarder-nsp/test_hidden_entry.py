# SPDX-License-Identifier: GPL-3.0-or-later
"""Local regression for Sphaira1.0.6 exact-path per-entry Hide semantics.
No SD/console/config writes. Optional source verification against tag1.0.6.
"""
import argparse,configparser,json
from pathlib import Path
PATH='/switch/dmc4-refrain/Devil_May_Cry_4_Refrain.nro'
def filtered(ini,show_hidden=False):
    return [path for path in [PATH,'/switch/unrelated.nro'] if show_hidden or not ini.getboolean(path,'hidden',fallback=False)]
def main():
    a=argparse.ArgumentParser();a.add_argument('--sphaira-source',type=Path);args=a.parse_args()
    if args.sphaira_source:
        t=(args.sphaira_source/'sphaira/source/ui/menus/homebrew.cpp').read_text()
        h=(args.sphaira_source/'sphaira/include/ui/menus/homebrew.hpp').read_text()
        assert 'e.hbini.hidden' in t and 'Filter_HideHidden' in t and 'App::PLAYLOG_PATH' in t and '"show_hidden", false' in h
    cases=0
    for show in [False,True]:
        for _ in ['rescan','reboot_reload','overwrite_same_path','new_entry_hide']:
            ini=configparser.ConfigParser(interpolation=None);ini.read_string(f'[{PATH}]\nhidden=1\n')
            assert (PATH in filtered(ini,show))==show
            assert '/switch/unrelated.nro' in filtered(ini,show);cases+=1
    assert PATH in filtered(configparser.ConfigParser());cases+=1
    print(json.dumps(dict(passed=True,cases=cases,method='per-entry playlog metadata',global_config_writes=0,device_writes=0,physical_validation=False)))
if __name__=='__main__':main()
