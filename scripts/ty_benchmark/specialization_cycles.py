# /// script
# requires-python = ">=3.12"
# dependencies = []
#
# [tool.uv]
# no-build = true
# exclude-newer = "P7D"
# require-build-hashes = true
# preview-features = ["build-dependency-hashes", "missing-exclude-newer-package-lock"]
# ///
"""Count Salsa cycle hits during explicit type argument validation.

Build with `cargo build --bin ty --features salsa/detailed-trace`. Run
`uv run specialization_cycles.py path/to/ty [check arguments...]` in the
project directory. The probe needs a dev build to see trace events. It
runs one worker, sends diagnostics to stderr and writes counts to stdout.
On Windows, pass an absolute path to the built ty.exe.

Locations consist of a file, subscript byte range and type parameter index.
Hits inside validation are attributed to the innermost active location.
Retries of those query keys can happen after validation returns. Enclosing
cycle heads may have different keys. Repeated inference counts additional
executions of the same `infer_*` query key. These associations do not
establish how much inference could be avoided by deferring the check.
"""

from __future__ import annotations

import json
import os
import re
import subprocess
import sys
from collections import Counter
from collections.abc import Iterable
from pathlib import PureWindowsPath

LOG = (
    "ty_project::db=trace,"
    "ty_python_semantic::types::infer::builder::subscript=trace,"
    "salsa::function::fetch=debug"
)
BEGIN = "Begin explicit type argument validation "
END = "End explicit type argument validation bounded="
KEY = r"(.+?\(Id\(\w+\)\))"
HIT = re.compile(r"hit cycle at " + KEY)
EVENT = re.compile(r"(WillExecute|WillIterateCycle) \{ database_key: " + KEY)


def summarize(lines: Iterable[str]) -> dict[str, object]:
    active: list[str] = []
    checks: Counter[str] = Counter()
    hits: Counter[str] = Counter()
    iterations: Counter[str] = Counter()
    hit_locations: Counter[str] = Counter()
    validation_keys: set[str] = set()
    seen_inference: set[str] = set()
    lookups = executions = repeats = nested_repeats = 0

    for line in lines:
        if BEGIN in line:
            active.append(line.split(BEGIN, 1)[1].strip())
            lookups += 1
        elif END in line:
            location = active.pop()
            if line.rstrip().endswith("true"):
                checks[location] += 1
        elif hit := HIT.search(line):
            key = hit.group(1)
            hits[key] += 1
            if active:
                hit_locations[active[-1]] += 1
                validation_keys.add(key)
        elif event := EVENT.search(line):
            kind, key = event.groups()
            if kind == "WillIterateCycle":
                iterations[key] += 1
            # A fixpoint retry executes the head without another WillExecute.
            if key.startswith("infer_"):
                executions += 1
                if key in seen_inference:
                    repeats += 1
                    if active:
                        nested_repeats += 1
                seen_inference.add(key)

    if active or not executions or (iterations and not hits):
        raise ValueError("Incomplete trace. Check the build flags and ty exit status.")

    return {
        "bound_lookups": lookups,
        "bound_or_constraint_checks": checks.total(),
        "distinct_check_locations": len(checks),
        "cycle_hits": hits.total(),
        "cycle_hits_in_validation": hit_locations.total(),
        "iterations": iterations.total(),
        "iterations_of_keys_hit_in_validation": sum(
            iterations[key] for key in validation_keys
        ),
        "inference_executions": executions,
        "repeated_inference_executions": repeats,
        "repeated_inference_executions_in_validation": nested_repeats,
        "cycle_hits_by_validation_location": hit_locations,
    }


def main() -> None:
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    ty, *args = sys.argv[1:]
    if sys.platform == "win32" and not PureWindowsPath(ty).is_absolute():
        raise SystemExit("On Windows, pass the absolute path to the built ty.exe.")
    env = os.environ | {
        "TY_LOG": LOG,
        "TY_MAX_PARALLELISM": "1",
        "RAYON_NUM_THREADS": "1",
    }
    with subprocess.Popen(
        [ty, "check", "--no-progress", "--output-format=concise", *args],
        env=env,
        stdout=sys.stderr,
        stderr=subprocess.PIPE,
        text=True,
    ) as check:
        assert check.stderr is not None
        result = summarize(check.stderr)
        if check.wait() not in (0, 1):
            raise SystemExit(check.returncode)
        print(json.dumps({"exit_code": check.returncode, **result}, indent=2))


if __name__ == "__main__":
    main()
