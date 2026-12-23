## What it does

Detects code after a `return`, `raise`, `break`, or `continue` in the same block. This includes code
after a compound statement such as an `if`/`else` when every branch exits. ty reports the first
unreachable statement in each block.

The rule skips cases where proving that a statement is unreachable requires evaluating a condition
or inferring a type. These include branches disabled with `if False`, code after `while True` loops
without a `break`, and code after `assert False` or a call that returns `Never`.

ty also skips unreachable blocks that appear to be deliberate safeguards. It uses the same heuristic
as `redundant-condition` and `redundant-condition-strict` to recognize defensive exits at the end of
a block. These include a `raise`, an assertion that could fail, a call that never returns (including
an awaited call), and `return NotImplemented`.

A function can contain an unreachable `yield` so that calling it returns an empty generator. The
rule allows a standalone `yield` if it's the only `yield` in the function and the only unreachable
statement in its block.

## Why is this bad?

Unreachable code can indicate a misplaced `return` or an indentation error.

## Example

```py
def greet(name: str) -> None:
    if not name:
        raise ValueError("Missing name")
        print(f"Hello, {name}!")  # error: [unreachable-after-terminal-statement]
```

Move the greeting outside the `if` block so that it runs when a name is provided.

```py
def greet(name: str) -> None:
    if not name:
        raise ValueError("Missing name")
    print(f"Hello, {name}!")
```

## See also

To find code made unreachable by a condition that's always true or always false, see
`redundant-condition` and `redundant-condition-strict`.
