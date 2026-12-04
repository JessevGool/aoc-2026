#!/usr/bin/env python3
"""Update the README table from Criterion's most recent benchmark results."""

import json
import platform
import re
from datetime import date
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
START = "<!-- benchmarks:start -->"
END = "<!-- benchmarks:end -->"


def format_time(nanoseconds):
    if nanoseconds < 1_000:
        return f"{nanoseconds:.2f} ns"
    if nanoseconds < 1_000_000:
        return f"{nanoseconds / 1_000:.2f} µs"
    if nanoseconds < 1_000_000_000:
        return f"{nanoseconds / 1_000_000:.2f} ms"
    return f"{nanoseconds / 1_000_000_000:.2f} s"


results = {}
for path in sorted((ROOT / "target/criterion").glob("day*_part*/new/estimates.json")):
    match = re.fullmatch(r"day(\d+)_part([12])", path.parent.parent.name)
    if match:
        estimate = json.loads(path.read_text())["mean"]["point_estimate"]
        results.setdefault(int(match[1]), {})[int(match[2])] = format_time(estimate)

if not results:
    raise SystemExit("No results found. Run `cargo bench --bench days` first.")

rows = [
    f"Measured {date.today().isoformat()} on {platform.system()} {platform.machine()}. "
    "Values are Criterion's estimated mean per run; input loading is excluded.",
    "",
    "| Day | Part 1 | Part 2 |",
    "| --- | ---: | ---: |",
]
for day, parts in sorted(results.items()):
    rows.append(f"| {day:02} | {parts.get(1, '—')} | {parts.get(2, '—')} |")

readme = ROOT / "README.md"
contents = readme.read_text()
if contents.count(START) != 1 or contents.count(END) != 1 or contents.index(START) > contents.index(END):
    raise SystemExit("README benchmark markers are missing or invalid.")
before, rest = contents.split(START, 1)
_, after = rest.split(END, 1)
readme.write_text(before + START + "\n" + "\n".join(rows) + "\n" + END + after)
