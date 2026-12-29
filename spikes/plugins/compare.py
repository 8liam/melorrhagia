#!/usr/bin/env python3
"""Runs the Blood and Rust benches in turns and prints one table.

Every run is a new process, so neither host gets the warmer processor. The table has the lowest mean of
all rounds for calls in process, which the rest of the machine disturbs least, and medians over the
rounds for the sandbox, where the wake is what counts.
"""

import statistics
import subprocess
import sys

PROCESS_ROUNDS = 15
SANDBOX_ROUNDS = 3
SANDBOX_TARGET = "aufx:lpas:appl"


def run(binary, command, target):
    """The table rows of one run, as (mode, numbers)."""
    output = subprocess.run([binary, command, target], capture_output=True, text=True, check=True).stdout
    rows = []
    for line in output.splitlines():
        if line.startswith("| "):
            cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
            rows.append((cells[2], [int(cell) for cell in cells[3:]]))
    return rows


def states(binary, target):
    """The saved state of each plugin in a target, by id. Plugins print lines of their own."""
    output = subprocess.run([binary, "state", target], capture_output=True, text=True, check=True).stdout
    return sorted(line for line in output.splitlines() if line.startswith("state "))


def change(rust, blood):
    return f"{(blood - rust) / rust * 100:+.0f}%"


def main():
    binaries = {"rust": sys.argv[1], "blood": sys.argv[2]}
    print("| Plugin, in process | Rust ns | Blood ns | Change | Allocations, Rust and Blood | Same saved state |")
    print("|---|---|---|---|---|---|")
    for target in sys.argv[3:]:
        means = {host: [] for host in binaries}
        allocations = {host: 0 for host in binaries}
        for _ in range(PROCESS_ROUNDS):
            for host, binary in binaries.items():
                [(_, numbers)] = run(binary, "bench", target)
                means[host].append(numbers[0])
                allocations[host] += numbers[4]
        rust, blood = min(means["rust"]), min(means["blood"])
        name = target.rsplit("/", 1)[-1]
        same = "yes" if states(binaries["rust"], target) == states(binaries["blood"], target) else "NO"
        print(
            f"| {name} | {rust} | {blood} | {change(rust, blood)} "
            f"| {allocations['rust']}, {allocations['blood']} | {same} |"
        )

    print()
    print(f"| {SANDBOX_TARGET}, sandbox | Rust ns | Blood ns | Change |")
    print("|---|---|---|---|")
    results = {host: {} for host in binaries}
    for _ in range(SANDBOX_ROUNDS):
        for host, binary in binaries.items():
            for mode, numbers in run(binary, "sandbox", SANDBOX_TARGET):
                results[host].setdefault(mode, []).append(numbers)
    for mode, rounds in results["rust"].items():
        for column, label in [(1, "median"), (2, "p99"), (3, "max")]:
            rust = round(statistics.median(numbers[column] for numbers in rounds))
            blood = round(statistics.median(numbers[column] for numbers in results["blood"][mode]))
            print(f"| {mode.removeprefix('sandbox, ')}, {label} | {rust} | {blood} | {change(rust, blood)} |")


main()
