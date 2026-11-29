"""Build ty twice, with and without a selection of local dependency patches."""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import shutil
import subprocess
import tarfile
import tempfile
import tomllib
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
# Only these versions are redirected to local sources. In particular, DashMap
# uses a different hashbrown and libstd ships a separate copy.
VERSIONS = {
    "boxcar": "0.2.14",
    "char_str": "0.0.4",
    "compact_str": "0.10.0",
    "hashbrown": "0.17.1",
    "indexmap": "2.14.2",
    "ordermap": "1.2.2",
    "smallvec": "1.16.4",
}
REGISTRY = "registry+https://github.com/rust-lang/crates.io-index"


def prepare(work: Path) -> None:
    """Export HEAD and extract pristine crates, checking each archive against Cargo.lock."""
    work.mkdir(parents=True)
    src = work / "src"
    src.mkdir()
    with tempfile.TemporaryFile() as snapshot:
        subprocess.run(
            ["git", "archive", "HEAD"], cwd=ROOT, stdout=snapshot, check=True
        )
        snapshot.seek(0)
        with tarfile.open(fileobj=snapshot) as archive:
            archive.extractall(src, filter="data")

    lock = src / "Cargo.lock"
    original = tomllib.loads(lock.read_text())
    home = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
    vendor = work / "vendor"
    vendor.mkdir()
    cfg = ["[patch.crates-io]"]
    for name, version in VERSIONS.items():
        packages = [
            package
            for package in original["package"]
            if package["name"] == name
            and package["version"] == version
            and package.get("source") == REGISTRY
        ]
        if len(packages) != 1:
            raise ValueError(f"Expected {name} {version} from crates.io in Cargo.lock")
        package = packages[0]
        stem = f"{name}-{version}"
        archives = (home / "registry/cache").glob(f"*/{stem}.crate")
        for path in archives:
            if hashlib.sha256(path.read_bytes()).hexdigest() == package["checksum"]:
                break
        else:
            raise ValueError(
                f"Missing {stem} with matching checksum. Run cargo fetch --locked."
            )
        with tarfile.open(path) as archive:
            archive.extractall(vendor, filter="data")
        cfg.append(f"{name} = {{ path = {json.dumps(str(vendor / stem))} }}")
        # Changes to a path source remove these two keys from the lockfile.
        del package["source"], package["checksum"]

    config = work / "vendor.toml"
    config.write_text("\n".join(cfg) + "\n")
    subprocess.run(
        ["cargo", "--config", str(config), "tree", "--offline", "-p", "ty"],
        cwd=src,
        stdout=subprocess.DEVNULL,
        check=True,
    )
    if tomllib.loads(lock.read_text()) != original:
        raise ValueError(
            "The dependency graph changed beyond the expected path overrides"
        )


def build(work: Path, label: str) -> None:
    """Keep compiler options, source paths, and dependency resolution fixed between builds."""
    env = os.environ | {
        "CARGO_TARGET_DIR": str(work / "target"),
        "CARGO_PROFILE_PROFILING_DEBUG": "line-tables-only",
        "CARGO_INCREMENTAL": "0",
    }
    subprocess.run(
        [
            "cargo",
            "--config",
            str(work / "vendor.toml"),
            "build",
            "--offline",
            "--locked",
            "--profile",
            "profiling",
            "--bin",
            "ty",
        ],
        env=env,
        cwd=work / "src",
        check=True,
    )
    shutil.copy2(work / "target/profiling/ty", work / f"ty-{label}")


def build_pair(work: Path, label: str, *, allocations: bool) -> None:
    """Instrument a separate binary so counting allocations doesn't bias the profiles."""
    build(work, label)
    if allocations:
        patch = str(HERE / "allocations.patch")
        src = work / "src"
        subprocess.run(["git", "apply", patch], cwd=src, check=True)
        try:
            build(work, f"counts-{label}")
        finally:
            subprocess.run(["git", "apply", "-R", patch], cwd=src, check=True)


def main() -> None:
    patches = {p.stem: p for p in (HERE / "patches").glob("*.patch")}
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "work", type=Path, help="A new, empty location outside the checkout"
    )
    parser.add_argument("patches", nargs="+", choices=sorted(patches))
    parser.add_argument(
        "--prepare-only",
        action="store_true",
        help="Verify the lockfile and apply patches without compiling",
    )
    parser.add_argument(
        "--allocations",
        action="store_true",
        help="Also build instrumented jemalloc binaries (Linux x86-64)",
    )
    args = parser.parse_args()
    if len(set(args.patches)) != len(args.patches):
        parser.error("Select each patch only once")
    work = args.work.resolve()
    if work.is_relative_to(ROOT):
        parser.error("Choose a directory outside the checkout")
    prepare(work)
    if not args.prepare_only:
        build_pair(work, "control", allocations=args.allocations)

    for name in args.patches:
        directory = work / "vendor" / f"{name}-{VERSIONS[name]}"
        subprocess.run(["git", "apply", str(patches[name])], cwd=directory, check=True)
    if not args.prepare_only:
        build_pair(work, "patched", allocations=args.allocations)


if __name__ == "__main__":
    main()
