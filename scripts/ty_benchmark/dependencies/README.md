# Measuring dependency changes in ty

The patches here are experiments. They only affect the binaries built by `build.py`. A normal Ruff or ty build still uses the registry versions in `Cargo.lock`.

| Patch       | Change                                                                                                                                               |
| ----------- | ---------------------------------------------------------------------------------------------------------------------------------------------------- |
| `boxcar`    | Reverse the array of bucket pointers and clear the top bit of the raw index with XOR. The logical bucket and entry order stay the same.              |
| `char_str`  | Decode inline lengths in `as_bytes`. Accept identical representations immediately and fall back to byte comparison if padding or storage can differ. |
| `hashbrown` | Skip a group probe when inserting into an empty table, and skip the tombstone test when the entire table fits in a group.                            |
| `indexmap`  | Mark both layers of `get_index_of` inline so callers can optimize empty and singleton lookups.                                                       |
| `smallvec`  | Check for inline space first in `push` and clone slices that fit inline directly, using the existing guard for panic cleanup.                        |

## Build a matched pair

Use Linux x86-64, Python 3.12 or newer, Git, the repository's Rust toolchain, and Valgrind 3.24 or newer. From the Ruff root, choose a new directory outside the checkout. Pass one patch name to isolate a change, or several names to test a combination.

```sh
cargo fetch --locked
scripts=scripts/ty_benchmark/dependencies
work=/tmp/ty-deps
python3 "$scripts/build.py" "$work" boxcar char_str hashbrown indexmap smallvec --allocations
```

The script exports the current Git HEAD, checks the crate archives against the lockfile checksums, and redirects seven crate versions to extracted copies in the work directory. Both builds use those same paths. `compact_str` and `ordermap` are unmodified in both. The other version of hashbrown used by DashMap and the copy inside the standard library are unaffected. The script rejects any other lockfile change. Use `--prepare-only` to check the graph and apply the patches without compiling.

`ty-control` uses pristine sources and `ty-patched` uses the selected patches. Both use the profiling profile, which disables release's fat LTO. The optional `--allocations` flag builds two more binaries with a counting wrapper around ty's existing jemalloc allocator. The wrapper is absent from the profiled binaries.

## Measure one project

Point the script at a prepared fixture from the [ty benchmarks](../README.md) or another Python project. Keep the environment, project revision and installed Python dependencies fixed between runs.

```sh
python3 "$scripts/measure.py" "$work" /path/to/project --simulate --allocations --rounds 2
size -A "$work/ty-control" "$work/ty-patched" | grep '^.text '
```

Each round runs a single-worker cold `ty check --output-format=concise --no-progress` for both builds and checks the exit code, stdout and stderr. The order alternates across rounds. Each output line is JSON. Compare counts on the same project and check repeat variation before interpreting a small delta.

- `Ir` counts executed instructions, including startup and diagnostic rendering.
- `--simulate` also reports data reads and writes (`Dr`, `Dw`), L1 instruction misses (`I1mr`), L1 data misses (`D1mr + D1mw`), and branch mispredictions (`Bcm + Bim`). Cachegrind uses a simplified cache hierarchy and branch predictor. These are simulated misses, with a 32 KiB instruction cache, 48 KiB data cache and 8 MiB last-level cache. None of the counts measures hardware cycles.
- `--allocations` counts requests to Rust's global allocator through the return of `ty::run`. Add `alloc`, `zeroed` and `realloc` for the request count. The corresponding byte totals charge the full requested new size on realloc. These totals describe allocation traffic. They do not measure peak memory or bytes copied.
- The ELF `.text` section measures static machine-code size. Increased inlining can reduce instruction counts while increasing code size and instruction-cache pressure.

These experiments compare complete binaries. Use one patch at a time to attribute a process-wide change to a dependency. The combined result includes interactions between patches and compiler code generation.
