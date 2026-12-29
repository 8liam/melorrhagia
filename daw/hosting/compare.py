#!/usr/bin/env python3
"""Compares the Blood plugin hosts with the Rust ones and prints the tables. Fails when a result differs.

First everything that must be the same: scanned descriptors, parameters and their texts, saved states,
the sound of a scripted performance, and the catalog file, which each side also reads from the other.
Then speed, in turns, each run in a new process. The first table has the lowest mean of all rounds, which
the rest of the machine disturbs least, and the sandbox table medians over the rounds.
"""

import os
import pathlib
import statistics
import subprocess
import sys
import tempfile

PROCESS_ROUNDS = 9
SANDBOX_ROUNDS = 3
SANDBOX_TARGET = "aufx:lpas:appl"


def run(binary, *arguments, env=None):
    done = subprocess.run([binary, *arguments], capture_output=True, text=True, env=env)
    if done.returncode != 0:
        sys.exit(f"{binary} {' '.join(arguments)}: {done.stderr}")
    return done.stdout


def rows(binary, command, target):
    """The table rows of one run, as (mode, numbers). Plugins print lines of their own."""
    table = []
    for line in run(binary, command, target).splitlines():
        if line.startswith("| "):
            cells = [cell.strip() for cell in line.strip("|").split("|")]
            table.append((cells[0], [int(cell) for cell in cells[1:]]))
    return table


def facts(binary, target):
    return [line for line in run(binary, "facts", target).splitlines() if line.startswith("fact ")]


def differences(rust, blood, target):
    """How many facts there are, and the pairs that differ."""
    left, right = facts(rust, target), facts(blood, target)
    if len(left) != len(right):
        return len(left), [(f"{len(left)} lines", f"{len(right)} lines")]
    return len(left), [pair for pair in zip(left, right) if pair[0] != pair[1]]


def same_catalog(rust, blood, targets):
    """Whether both write the same catalog file, and each reads that of the other."""
    folders = os.pathsep.join(sorted({str(pathlib.Path(path).parent) for path in targets if "/" in path}))
    with tempfile.TemporaryDirectory() as made:
        def catalog(binary, config, *arguments):
            folder = pathlib.Path(made, config)
            folder.mkdir(exist_ok=True)
            env = {**os.environ, "CLAP_PATH": folders, "VST3_PATH": folders, "MELORRHAGIA_CONFIG_DIR": str(folder)}
            return run(binary, "catalog", *arguments, env=env)

        lists = [catalog(rust, "rust"), catalog(blood, "blood")]
        files = [pathlib.Path(made, side, "plugin-cache.json").read_bytes() for side in ("rust", "blood")]
        lists += [catalog(blood, "rust", "cached"), catalog(rust, "blood", "cached")]
    print(f"Catalog: {len(lists[0].splitlines())} plugins, {len(files[0])} bytes")
    return files[0] == files[1] and all(found == lists[0] for found in lists)


def change(rust, blood):
    return f"{(blood - rust) / rust * 100:+.0f}%"


def main():
    rust, blood, *targets = sys.argv[1:]
    binaries = {"rust": rust, "blood": blood}
    failed = False
    if not same_catalog(rust, blood, targets):
        print("The catalog files differ")
        failed = True

    print("| Plugin, in process | Rust ns | Blood ns | Change | Allocations, Rust and Blood | Same results |")
    print("|---|---:|---:|---:|---|---|")
    for target in targets:
        count, unequal = differences(rust, blood, target)
        means = {host: [] for host in binaries}
        allocations = {host: 0 for host in binaries}
        for _ in range(PROCESS_ROUNDS):
            for host, binary in binaries.items():
                [(_, numbers)] = rows(binary, "bench", target)
                means[host].append(numbers[0])
                allocations[host] += numbers[4]
        best = {host: min(found) for host, found in means.items()}
        print(
            f"| {target.rsplit('/', 1)[-1]} | {best['rust']} | {best['blood']} | {change(*best.values())} "
            f"| {allocations['rust']}, {allocations['blood']} | {count - len(unequal)} of {count} |"
        )
        for pair in unequal:
            print(f"differs:\n  {pair[0][:300]}\n  {pair[1][:300]}", file=sys.stderr)
        failed = failed or bool(unequal) or allocations["blood"] > 0

    print(f"\n| {SANDBOX_TARGET}, sandbox | Rust ns | Blood ns | Change |")
    print("|---|---:|---:|---:|")
    results = {host: {} for host in binaries}
    for _ in range(SANDBOX_ROUNDS):
        for host, binary in binaries.items():
            for mode, numbers in rows(binary, "sandbox", SANDBOX_TARGET):
                results[host].setdefault(mode, []).append(numbers)
    for mode in results["rust"]:
        for column, label in [(1, "median"), (2, "p99"), (3, "longest")]:
            both = [round(statistics.median(found[column] for found in results[host][mode])) for host in binaries]
            print(f"| {mode}, {label} | {both[0]} | {both[1]} | {change(*both)} |")
    sys.exit(1 if failed else 0)


main()
