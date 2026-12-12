"""Render the Homebrew formula from a release's SHA256SUMS on stdin."""

import re
import sys
from pathlib import Path

tag = sys.argv[1]
if not re.fullmatch(r"v\d+\.\d+\.\d+", tag):
    sys.exit(f"Invalid release tag: {tag}")

checksums = {}
for line in sys.stdin:
    digest, filename = line.split()
    if not re.fullmatch(r"[0-9a-f]{64}", digest) or filename in checksums:
        sys.exit(f"Invalid checksum entry for {filename}")
    checksums[filename] = digest

template = Path(__file__).with_name("rcal.rb.in").read_text()


def checksum(match):
    archive = f"rcal-{tag}-{match[1]}.tar.gz"
    if archive not in checksums:
        sys.exit(f"Missing checksum for {archive}")
    return checksums[archive]


print(re.sub(r"@sha256:([\w-]+)@", checksum, template.replace("@version@", tag[1:])), end="")
