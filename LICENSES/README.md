# LICENSES/

This directory preserves exact license/notice texts copied from the audited
source tree.

The filename chosen here is only descriptive. It does not change the license
grant contained in the original text or source headers.

Important distinctions:

- `MPL-2.0-touchHLE.txt` governs touchHLE source covered by MPL.
- touchHLE separately states that its distributed binaries are
  `GPL-3.0-or-later`; the GPLv3 text is preserved here, while the "or later"
  grant comes from touchHLE's own licensing notice.
- the Sphaira-derived packer is conservatively mapped as `GPL-3.0-only` because
  the pinned Sphaira source/repository did not provide an explicit
  later-version grant for the relevant code.
- OpenAL Soft source headers provide the `LGPL-2.0-or-later` version choice;
  its bundled COPYING file contains the historical GNU Library GPL v2 text.
- component-local license files in the actual source tree remain authoritative
  for their covered files.
