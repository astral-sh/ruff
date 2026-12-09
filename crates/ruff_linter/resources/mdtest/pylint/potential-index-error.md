# `potential-index-error` (`PLE0643`)

```toml
target-version = "py315"
lint.select = ["PLE0643"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Literal sequence bounds

Ruff reports literal indices outside the bounds of a sequence, including large positive and negative integers.

```py
# snapshot: potential-index-error
print([1, 2, 3][3])  # PLE0643
# snapshot: potential-index-error
print([1, 2, 3][-4])  # PLE0643
# snapshot: potential-index-error
print([1, 2, 3][999999999999999999999999999999999999999999])  # PLE0643
# snapshot: potential-index-error
print([1, 2, 3][-999999999999999999999999999999999999999999])  # PLE0643
```

```snapshot
error[PLE0643]: Expression is likely to raise `IndexError`
 --> src/mdtest_snippet.py:2:17
  |
2 | print([1, 2, 3][3])  # PLE0643
  |                 ^


error[PLE0643]: Expression is likely to raise `IndexError`
 --> src/mdtest_snippet.py:4:17
  |
4 | print([1, 2, 3][-4])  # PLE0643
  |                 ^^


error[PLE0643]: Expression is likely to raise `IndexError`
 --> src/mdtest_snippet.py:6:17
  |
6 | print([1, 2, 3][999999999999999999999999999999999999999999])  # PLE0643
  |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[PLE0643]: Expression is likely to raise `IndexError`
 --> src/mdtest_snippet.py:8:17
  |
8 | print([1, 2, 3][-999999999999999999999999999999999999999999])  # PLE0643
  |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Indices at either valid boundary and a slice are accepted.

```py
print([1, 2, 3][2])  # OK
print([1, 2, 3][0])  # OK
print([1, 2, 3][-3])  # OK
print([1, 2, 3][3:])  # OK
```

A starred element makes the runtime length unknown, so Ruff does not infer an out-of-range index.

```py
a = (1, 2, 3)
print((*a, 9)[2])  # OK
print([*a, *a][2])  # OK
print((*a,)[5])  # OK
print([*a, 1][-10])  # OK
```
