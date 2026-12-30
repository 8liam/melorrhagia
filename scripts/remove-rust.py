#!/usr/bin/env python3
"""Deletes the Rust sources from this checkout and rewrites what only they needed.

    scripts/remove-rust.py          changes the working tree, commits nothing
    scripts/remove-rust.py --list   only prints the mentions of Rust that a person has to rewrite

What goes, what stays and why is in docs/without-rust.md. Run it on a clean branch and look at the
diff. It stops where a file no longer looks as it expects, and it deletes itself.
"""
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

GONE = """
crates Cargo.toml Cargo.lock clippy.toml deny.toml rust-toolchain.toml .github/cargo
scripts/cargo-slot.sh scripts/seed-target.sh scripts/prune-targets.sh scripts/install-nextest.sh
scripts/install-linux-build-deps.sh scripts/package-unix.sh scripts/blood/capture.sh
scripts/blood/capture-sheets.py scripts/codecs packaging/linux packaging/macos
daw/codec-compare daw/codec-mp3/compare daw/codec-mp3/compare.sh
daw/hosting/rust-bench daw/hosting/compare.py
scripts/remove-rust.py
""".split()

# Records of the past may name Rust paths. The rest should say what is true now.
HISTORY = ("docs/port-plan.md", "docs/porting", "docs/without-rust.md")
MENTION = r"crates/|[Cc]argo[ .-]|rustup|rustfmt|cargo-slot|parity\.sh (speed|[a-z]+-speed|instances|device)"


def git(*words):
    return subprocess.run(["git", *words], cwd=ROOT, check=True, capture_output=True, text=True).stdout


def rewrite(name, *changes):
    """Replaces each old text, which has to be there once."""
    path = ROOT / name
    text = path.read_text()
    for old, new in changes:
        if text.count(old) != 1:
            sys.exit(f"{name}: expected once, found {text.count(old)} times:\n{old}")
        text = text.replace(old, new)
    path.write_text(text)


def without_blocks(text, indent, is_gone):
    """Drops each block that starts at `indent` and fits, with the comment above it."""
    out, comment, dropping = [], [], False
    for line in text.splitlines(keepends=True):
        depth = len(line) - len(line.lstrip(" "))
        if line.strip() and depth <= indent:
            if depth == indent and line.lstrip().startswith("#"):
                comment.append(line)
                dropping = False
                continue
            dropping = depth == indent and is_gone(line)
            if not dropping:
                out += comment
            comment = []
        if not dropping:
            if line.strip() or not comment:
                out.append(line)
    return "".join(out + comment)


def change_ci():
    path = ROOT / ".github/workflows/ci.yml"
    jobs = ("fmt:", "dependencies:", "test:", "prune-caches:")
    text = without_blocks(path.read_text(), 2, lambda line: line.strip() in jobs)
    text = re.sub(r"\nenv:\n(?:  .*\n)+", "", text, count=1)
    path.write_text(text)
    rewrite(
        ".github/workflows/ci.yml",
        ("  cancel-in-progress: true\n", "  # On main a run finishes, so each system gets a result.\n"
         "  cancel-in-progress: ${{ github.ref != 'refs/heads/main' }}\n"),
        ("      rust: ${{ steps.find.outputs.rust }}\n", "      blood: ${{ steps.find.outputs.blood }}\n"),
        ("          rust=false\n", "          blood=false\n"),
        (".github/workflows/ci.yml) rust=true; site=true ;;", ".github/workflows/*) blood=true; site=true ;;"),
        ("                .github/cargo/*) rust=true ;;\n", ""),
        ("                # A test reads this document.\n                docs/mcp.md) rust=true ;;\n", ""),
        ("                # Blood code has its own workflow, blood.yml.\n"
         "                daw/* | workspace.blood | blood-lint.json) ;;\n",
         "                .github/actions/*) blood=true ;;\n"),
        ("                */*) rust=true ;;\n", "                */*) blood=true ;;\n"),
        ("                *) rust=true ;;\n", "                *) blood=true ;;\n"),
        ("            rust=true\n            site=true\n", "            blood=true\n            site=true\n"),
        ('          echo "rust=$rust"', '          echo "blood=$blood"'),
        ("    needs: [changes, fmt, dependencies, test, installers, site]",
         "    needs: [changes, blood, dependencies, installers, site]"),
        ("  installers:\n", """  blood:
    name: Blood
    needs: changes
    if: needs.changes.outputs.blood == 'true'
    uses: ./.github/workflows/blood.yml

  dependencies:
    name: Check dependencies
    runs-on: ubuntu-24.04
    timeout-minutes: 5
    steps:
      - uses: actions/checkout@fbc6f3992d24b796d5a048ff273f7fcc4a7b6c09 # v5.1.0
        with:
          persist-credentials: false
      - run: scripts/check-blood-deps.sh

  installers:
"""),
    )
    # The Blood jobs become a part of "CI passed", the one check that main requires.
    path = ROOT / ".github/workflows/blood.yml"
    text, count = re.subn(r"on:\n  push:\n.*?  workflow_dispatch:\n", "on:\n  workflow_call:\n  workflow_dispatch:\n",
                          path.read_text(), count=1, flags=re.S)
    if count != 1:
        sys.exit("blood.yml: its triggers look different")
    path.write_text(text)


def change_release():
    path = ROOT / ".github/workflows/release.yml"
    text = path.read_text()
    # A step starts with "- " and ends at the next one, or at the next job.
    steps = re.split(r"(?m)^(?=      - |  \w)", text)
    text = "".join(step for step in steps if "if: env.PACKAGE_FROM == 'rust'" not in step)
    text = text.replace("        if: env.PACKAGE_FROM == 'blood'\n", "")
    text, count = re.subn(r'          if \[\[ "\$PACKAGE_FROM" == blood \]\]; then\n  (.*\n)  (.*\n)          else\n.*?          fi\n',
                          r"\1\2", text, count=1, flags=re.S)
    text, more = re.subn(r"\nenv:\n(?:  .*\n)+", "", text, count=1)
    text = re.sub(r"            target: .*\n", "", text)
    text = text.replace("version from Cargo.toml or the Blood launcher", "version from the launcher")
    if count != 1 or more != 1 or "PACKAGE_FROM" in text or re.search("cargo|rust", text, re.I):
        sys.exit("release.yml: something of Rust would be left")
    path.write_text(text)


def change_scripts():
    path = ROOT / "daw/parity.sh"
    text = path.read_text()
    start, end = text.index("# Lays out the files that"), text.index("# The servers compare each other")
    body = text[start:end].rstrip() + "\n"
    # Only Rust could write new archives.
    body = re.sub(r"    if \[\[ \$order == pack \]\]( &&.*)?; then\n(?:     .*\n)+    fi\n", "", body)
    lock = text[text.index("# Blood wants a lock file"):start]
    path.write_text("""#!/usr/bin/env bash
# Repeats what the Rust version of Melorrhagia did, against the files in daw/parity/frozen/data.
# Everything has to be bit equal. See docs/without-rust.md.
#
#   daw/parity.sh [PART]...         every part but mcp, or those named
#   daw/parity.sh mcp               the MCP server, which needs two more programs
#   daw/parity.sh record PART...    writes the new answers into those files, after a change of sound or
#                                   behaviour that was meant
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

if [[ ! ${1:-} =~ ^(frozen|record)$ ]]; then set -- frozen "$@"; fi

""" + lock + body.replace("^(frozen|record|pack)$", "^(frozen|record)$"))

    rewrite("daw/hosting/run.sh", ("#   daw/hosting/run.sh compare    compares results, catalog and speed with the Rust hosts, which it builds\n", ""),
            ('    echo "usage: $0 [compare]" >&2', '    echo "usage: $0" >&2'))
    path = ROOT / "daw/hosting/run.sh"
    text = re.sub(r"compare\)\n.*?    ;;\n", "", path.read_text(), count=1, flags=re.S)
    path.write_text(text.replace("\nroot=$(cd ../.. && pwd)\n", "\n"))
    rewrite("scripts/package-blood.sh", (re.search(
        r"# While both languages are built, both have to agree\.\nif .*?\nfi\n",
        (ROOT / "scripts/package-blood.sh").read_text(), re.S).group(0), ""))
    rewrite("workspace.blood", (" `crates/` holds the Rust reference until the port is done.", ""))


def change_github():
    path = ROOT / ".github/dependabot.yml"
    parts = path.read_text().split("  - package-ecosystem: ")
    path.write_text("  - package-ecosystem: ".join(part for part in parts if not part.startswith("cargo\n")))
    rewrite(".github/PULL_REQUEST_TEMPLATE.md",
            ("`cargo fmt`, clippy and the tests pass for the crates I changed",
             "`blood check`, `blood lint` and the tests pass for the packages I changed, and `daw/parity.sh` does too"))


def mentions():
    found = subprocess.run(["git", "grep", "-InE", MENTION, "--", ".", *(f":!{name}*" for name in HISTORY)],
                           cwd=ROOT, capture_output=True, text=True).stdout.splitlines()
    return [line for line in found if (ROOT / line.split(":")[0]).exists() and not line.startswith("crates/")
            and line.split(":")[0] not in GONE]


def main():
    if sys.argv[1:] != ["--list"]:
        if sys.argv[1:]:
            sys.exit(__doc__)
        if git("status", "--porcelain", "--untracked-files=no"):
            sys.exit("commit or put away your changes first")
        change_ci()
        change_release()
        change_scripts()
        change_github()
        git("rm", "-r", "-q", "--", *GONE)
    left = mentions()
    print(f"{len(left)} lines still speak of Rust paths or tools. Rewrite them by hand:")
    counts = {}
    for line in left:
        counts[line.split(":")[0]] = counts.get(line.split(":")[0], 0) + 1
    for name, count in sorted(counts.items()):
        print(f"  {count:3} {name}")


if __name__ == "__main__":
    main()
