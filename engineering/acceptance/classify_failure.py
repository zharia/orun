#!/usr/bin/env python3
"""Classify a CI log into a useful first-pass failure domain."""
import argparse
from pathlib import Path
import re
RULES = [
    ("infrastructure", r"rate limit|502 bad gateway|503 service unavailable|runner.*lost|network is unreachable|temporary failure in name resolution|blobnotfound"),
    ("cache", r"cache.*(miss|incompatible)|redox.*revision mismatch|unexpected origin|checksum|sha256"),
    ("toolchain", r"could not compile|error\[E\d+\]|rustc.*not found|cargo.*not found|linker.*not found"),
    ("package", r"repo\.toml|pkgar|package.*(missing|install|signature)|dependency.*resolution"),
    ("ssh-authentication", r"password authentication (rejected|failed)|permission denied \(password\)|ssh\.auth"),
    ("ssh-protocol", r"key exchange|ext_info|subsystem.*(rejected|acknowledgement)|sftp init|unexpected packet|channel.*closed"),
    ("filesystem", r"symlink|no such file|permission denied|rename|readdir|mkdir|rmdir|scheme.*mount"),
    ("test-harness", r"missing required|unrecognized arguments|traceback|assertionerror|command not found"),
]
def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("log", type=Path)
    content = parser.parse_args().log.read_text(encoding="utf-8", errors="replace")
    for category, pattern in RULES:
        matches = list(re.finditer(pattern, content, re.IGNORECASE))
        if matches:
            match = matches[-1]
            excerpt = content[max(0, match.start()-180):min(len(content), match.end()+260)].strip()
            print(f"category={category}")
            print("evidence=" + excerpt.replace("\n", " "))
            return 0
    print("category=unclassified")
    print("evidence=No known failure signature matched; inspect the complete log.")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
