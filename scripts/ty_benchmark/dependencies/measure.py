"""Compare two ty binaries on one prepared project. Cachegrind runs are single-threaded."""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "src"))
from benchmark import cli_benchmark_environment

ARGS = ["check", "--output-format=concise", "--no-progress"]
MODEL = [
    "--cache-sim=yes",
    "--branch-sim=yes",
    "--I1=32768,8,64",
    "--D1=49152,12,64",
    "--LL=8388608,16,64",
]


def events(path: Path) -> dict[str, int]:
    """Read Cachegrind's process totals without depending on the event order."""
    names = []
    with path.open() as f:
        for line in f:
            if line.startswith("events: "):
                names = line.split()[1:]
            elif line.startswith("summary: "):
                counts = [int(x) for x in line.split()[1:]]
                return dict(zip(names, counts, strict=True))
    raise ValueError(f"No Cachegrind totals in {path}")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("work", type=Path)
    parser.add_argument("project", type=Path)
    parser.add_argument(
        "--simulate", action="store_true", help="Model cache and branch behavior"
    )
    parser.add_argument(
        "--allocations",
        action="store_true",
        help="Run the separate instrumented binaries",
    )
    parser.add_argument("--rounds", type=int, default=1)
    args = parser.parse_args()
    if args.rounds < 1:
        parser.error("--rounds must be positive")

    work = args.work.resolve()
    project = args.project.resolve()
    env = cli_benchmark_environment(project, single_threaded=True)
    expected = None

    def run(command: list[str], *, counting: bool = False) -> list[int] | None:
        nonlocal expected
        result = subprocess.run(
            command, cwd=project, env=env, capture_output=True, check=False
        )
        stderr = result.stderr
        if result.returncode not in (0, 1):
            raise RuntimeError(
                f"{command} failed ({result.returncode}) {stderr[:500]!r}"
            )
        counts = None
        if counting:
            stderr, marker, payload = stderr.rpartition(b"TY_ALLOC_COUNTS ")
            if not marker:
                raise ValueError("No allocator totals. Rebuild with --allocations.")
            raw = json.loads(payload)
            if not isinstance(raw, list) or any(type(x) is not int for x in raw):
                raise ValueError("Invalid allocator totals")
            counts = [int(x) for x in raw]
        actual = (result.returncode, result.stdout, stderr)
        if expected is None:
            expected = actual
        elif actual != expected:
            raise ValueError(f"Diagnostics or exit status changed for {command}")
        return counts

    with tempfile.TemporaryDirectory() as temp:
        profile = Path(temp) / "cachegrind.out"
        for i in range(args.rounds):
            order = ("control", "patched") if i % 2 == 0 else ("patched", "control")
            for label in order:
                exe = str(work / f"ty-{label}")
                run([exe, *ARGS])
                run(
                    [
                        "valgrind",
                        "--tool=cachegrind",
                        f"--cachegrind-out-file={profile}",
                        f"--log-file={Path(temp) / 'log'}",
                        *(MODEL if args.simulate else []),
                        exe,
                        *ARGS,
                    ]
                )
                row = {"build": label, "round": i + 1, "events": events(profile)}
                if args.allocations:
                    counts = run(
                        [str(work / f"ty-counts-{label}"), *ARGS], counting=True
                    )
                    if counts is None or not any(counts):
                        raise ValueError("Missing allocation counts")
                    row["allocations"] = dict(
                        zip(
                            (
                                "alloc",
                                "alloc_bytes",
                                "zeroed",
                                "zeroed_bytes",
                                "realloc",
                                "realloc_bytes",
                                "realloc_old_bytes",
                                "dealloc",
                                "dealloc_bytes",
                            ),
                            counts,
                            strict=True,
                        )
                    )
                print(json.dumps(row), flush=True)


if __name__ == "__main__":
    main()
