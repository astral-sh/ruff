# `duplicate-bases` (`PLE0241`)

```toml
target-version = "py315"
lint.select = ["PLE0241"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Duplicate base classes

A repeated base is reported and removed. The fix preserves any trailing comma and any distinct base
that follows the duplicate.

```py
class A: ...


class B: ...
```

<!-- fmt:off -->

```py
# snapshot: duplicate-bases
class F1(A, A):
    ...
```

```snapshot
error[PLE0241]: Duplicate base `A` for class `F1`
 --> src/mdtest_snippet.py:6:13
  |
6 | class F1(A, A):
  |             ^
help: Remove duplicate base
  |
5 | # snapshot: duplicate-bases
  - class F1(A, A):
6 + class F1(A):
7 |     ...
  |
```

```py
# snapshot: duplicate-bases
class F2(A, A,):
    ...
```

```snapshot
error[PLE0241]: Duplicate base `A` for class `F2`
 --> src/mdtest_snippet.py:9:13
  |
9 | class F2(A, A,):
  |             ^
help: Remove duplicate base
   |
8  | # snapshot: duplicate-bases
   - class F2(A, A,):
9  + class F2(A,):
10 |     ...
   |
```

```py
# snapshot: duplicate-bases
class G1(A, A, B):
    ...
```

```snapshot
error[PLE0241]: Duplicate base `A` for class `G1`
  --> src/mdtest_snippet.py:12:13
   |
12 | class G1(A, A, B):
   |             ^
help: Remove duplicate base
   |
11 | # snapshot: duplicate-bases
   - class G1(A, A, B):
12 + class G1(A, B):
13 |     ...
   |
```

```py
# snapshot: duplicate-bases
class G2(A, A, B,):
    ...
```

```snapshot
error[PLE0241]: Duplicate base `A` for class `G2`
  --> src/mdtest_snippet.py:15:13
   |
15 | class G2(A, A, B,):
   |             ^
help: Remove duplicate base
   |
14 | # snapshot: duplicate-bases
   - class G2(A, A, B,):
15 + class G2(A, B,):
16 |     ...
   |
```

<!-- fmt:on -->

Distinct bases and classes without a base are accepted.

```py
class C: ...


class D(C): ...


class E(A, C): ...
```
