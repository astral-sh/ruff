# `yoda-conditions` (`SIM300`)

```toml
target-version = "py315"
lint.select = ["SIM300"]
```

## Literal comparisons

A literal on the left of a comparison with a variable is reported. The safe fix swaps the operands
and reverses the ordering operator when needed.

```py
"yoda" == compare  # snapshot: yoda-conditions
42 == age  # snapshot: yoda-conditions
("a", "b") == compare  # snapshot: yoda-conditions
"yoda" <= compare  # snapshot: yoda-conditions
"yoda" < compare  # snapshot: yoda-conditions
42 > age  # snapshot: yoda-conditions
-42 > age  # snapshot: yoda-conditions
+42 > age  # snapshot: yoda-conditions
```

```snapshot
error[SIM300]: Yoda condition detected
 --> src/mdtest_snippet.py:1:1
  |
1 | "yoda" == compare  # snapshot: yoda-conditions
  | ^^^^^^^^^^^^^^^^^
help: Rewrite as `compare == "yoda"`
  |
  - "yoda" == compare  # snapshot: yoda-conditions
1 + compare == "yoda"  # snapshot: yoda-conditions
2 | 42 == age  # snapshot: yoda-conditions
  |


error[SIM300]: Yoda condition detected
 --> src/mdtest_snippet.py:2:1
  |
2 | 42 == age  # snapshot: yoda-conditions
  | ^^^^^^^^^
help: Rewrite as `age == 42`
  |
1 | "yoda" == compare  # snapshot: yoda-conditions
  - 42 == age  # snapshot: yoda-conditions
2 + age == 42  # snapshot: yoda-conditions
3 | ("a", "b") == compare  # snapshot: yoda-conditions
  |


error[SIM300]: Yoda condition detected
 --> src/mdtest_snippet.py:3:1
  |
3 | ("a", "b") == compare  # snapshot: yoda-conditions
  | ^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as `compare == ("a", "b")`
  |
2 | 42 == age  # snapshot: yoda-conditions
  - ("a", "b") == compare  # snapshot: yoda-conditions
3 + compare == ("a", "b")  # snapshot: yoda-conditions
4 | "yoda" <= compare  # snapshot: yoda-conditions
  |


error[SIM300]: Yoda condition detected
 --> src/mdtest_snippet.py:4:1
  |
4 | "yoda" <= compare  # snapshot: yoda-conditions
  | ^^^^^^^^^^^^^^^^^
help: Rewrite as `compare >= "yoda"`
  |
3 | ("a", "b") == compare  # snapshot: yoda-conditions
  - "yoda" <= compare  # snapshot: yoda-conditions
4 + compare >= "yoda"  # snapshot: yoda-conditions
5 | "yoda" < compare  # snapshot: yoda-conditions
  |


error[SIM300]: Yoda condition detected
 --> src/mdtest_snippet.py:5:1
  |
5 | "yoda" < compare  # snapshot: yoda-conditions
  | ^^^^^^^^^^^^^^^^
help: Rewrite as `compare > "yoda"`
  |
4 | "yoda" <= compare  # snapshot: yoda-conditions
  - "yoda" < compare  # snapshot: yoda-conditions
5 + compare > "yoda"  # snapshot: yoda-conditions
6 | 42 > age  # snapshot: yoda-conditions
  |


error[SIM300]: Yoda condition detected
 --> src/mdtest_snippet.py:6:1
  |
6 | 42 > age  # snapshot: yoda-conditions
  | ^^^^^^^^
help: Rewrite as `age < 42`
  |
5 | "yoda" < compare  # snapshot: yoda-conditions
  - 42 > age  # snapshot: yoda-conditions
6 + age < 42  # snapshot: yoda-conditions
7 | -42 > age  # snapshot: yoda-conditions
  |


error[SIM300]: Yoda condition detected
 --> src/mdtest_snippet.py:7:1
  |
7 | -42 > age  # snapshot: yoda-conditions
  | ^^^^^^^^^
help: Rewrite as `age < -42`
  |
6 | 42 > age  # snapshot: yoda-conditions
  - -42 > age  # snapshot: yoda-conditions
7 + age < -42  # snapshot: yoda-conditions
8 | +42 > age  # snapshot: yoda-conditions
  |


error[SIM300]: Yoda condition detected
 --> src/mdtest_snippet.py:8:1
  |
8 | +42 > age  # snapshot: yoda-conditions
  | ^^^^^^^^^
help: Rewrite as `age < +42`
  |
7 | -42 > age  # snapshot: yoda-conditions
  - +42 > age  # snapshot: yoda-conditions
8 + age < +42  # snapshot: yoda-conditions
  |
```

## Constants and compound expressions

Named constants, qualified constants, arithmetic expressions, tightly spaced comparisons, and a
nonempty dictionary are also rewritten.

<!-- fmt:off -->

```py
YODA == age  # snapshot: yoda-conditions
YODA > age  # snapshot: yoda-conditions
YODA >= age  # snapshot: yoda-conditions
JediOrder.YODA == age  # snapshot: yoda-conditions
0 < (number - 100)  # snapshot: yoda-conditions
# snapshot: yoda-conditions
B<A[0][0]or B
# snapshot: yoda-conditions
B or(B)<A[0][0]
# snapshot: yoda-conditions
{"non-empty-dict": "is-ok"} == DummyHandler.CONFIG

```

<!-- fmt:on -->

```snapshot
error[SIM300]: Yoda condition detected
 --> src/mdtest_snippet.py:1:1
  |
1 | YODA == age  # snapshot: yoda-conditions
  | ^^^^^^^^^^^
help: Rewrite as `age == YODA`
  |
  - YODA == age  # snapshot: yoda-conditions
1 + age == YODA  # snapshot: yoda-conditions
2 | YODA > age  # snapshot: yoda-conditions
  |


error[SIM300]: Yoda condition detected
 --> src/mdtest_snippet.py:2:1
  |
2 | YODA > age  # snapshot: yoda-conditions
  | ^^^^^^^^^^
help: Rewrite as `age < YODA`
  |
1 | YODA == age  # snapshot: yoda-conditions
  - YODA > age  # snapshot: yoda-conditions
2 + age < YODA  # snapshot: yoda-conditions
3 | YODA >= age  # snapshot: yoda-conditions
  |


error[SIM300]: Yoda condition detected
 --> src/mdtest_snippet.py:3:1
  |
3 | YODA >= age  # snapshot: yoda-conditions
  | ^^^^^^^^^^^
help: Rewrite as `age <= YODA`
  |
2 | YODA > age  # snapshot: yoda-conditions
  - YODA >= age  # snapshot: yoda-conditions
3 + age <= YODA  # snapshot: yoda-conditions
4 | JediOrder.YODA == age  # snapshot: yoda-conditions
  |


error[SIM300]: Yoda condition detected
 --> src/mdtest_snippet.py:4:1
  |
4 | JediOrder.YODA == age  # snapshot: yoda-conditions
  | ^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as `age == JediOrder.YODA`
  |
3 | YODA >= age  # snapshot: yoda-conditions
  - JediOrder.YODA == age  # snapshot: yoda-conditions
4 + age == JediOrder.YODA  # snapshot: yoda-conditions
5 | 0 < (number - 100)  # snapshot: yoda-conditions
  |


error[SIM300]: Yoda condition detected
 --> src/mdtest_snippet.py:5:1
  |
5 | 0 < (number - 100)  # snapshot: yoda-conditions
  | ^^^^^^^^^^^^^^^^^^
help: Rewrite as `(number - 100) > 0`
  |
4 | JediOrder.YODA == age  # snapshot: yoda-conditions
  - 0 < (number - 100)  # snapshot: yoda-conditions
5 + (number - 100) > 0  # snapshot: yoda-conditions
6 | # snapshot: yoda-conditions
  |


error[SIM300]: Yoda condition detected
 --> src/mdtest_snippet.py:7:1
  |
7 | B<A[0][0]or B
  | ^^^^^^^^^
help: Rewrite as `A[0][0] > B`
  |
6 | # snapshot: yoda-conditions
  - B<A[0][0]or B
7 + A[0][0] > B or B
8 | # snapshot: yoda-conditions
  |


error[SIM300]: Yoda condition detected
 --> src/mdtest_snippet.py:9:5
  |
9 | B or(B)<A[0][0]
  |     ^^^^^^^^^^^
help: Rewrite as `A[0][0] > (B)`
   |
8  | # snapshot: yoda-conditions
   - B or(B)<A[0][0]
9  + B or A[0][0] > (B)
10 | # snapshot: yoda-conditions
   |


error[SIM300]: Yoda condition detected
  --> src/mdtest_snippet.py:11:1
   |
11 | {"non-empty-dict": "is-ok"} == DummyHandler.CONFIG
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as `DummyHandler.CONFIG == {"non-empty-dict": "is-ok"}`
   |
10 | # snapshot: yoda-conditions
   - {"non-empty-dict": "is-ok"} == DummyHandler.CONFIG
11 + DummyHandler.CONFIG == {"non-empty-dict": "is-ok"}
   |
```

## Collection operands

A literal list or empty dictionary compared with an uppercase constant on its right is reported
under the stable rule configuration.

<!-- fmt:off -->

```py
# snapshot: yoda-conditions
['upper'] == UPPER_LIST
# snapshot: yoda-conditions
{} == DummyHandler.CONFIG
```

<!-- fmt:on -->

```snapshot
error[SIM300]: Yoda condition detected
 --> src/mdtest_snippet.py:2:1
  |
2 | ['upper'] == UPPER_LIST
  | ^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as `UPPER_LIST == ['upper']`
  |
1 | # snapshot: yoda-conditions
  - ['upper'] == UPPER_LIST
2 + UPPER_LIST == ['upper']
3 | # snapshot: yoda-conditions
  |


error[SIM300]: Yoda condition detected
 --> src/mdtest_snippet.py:4:1
  |
4 | {} == DummyHandler.CONFIG
  | ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as `DummyHandler.CONFIG == {}`
  |
3 | # snapshot: yoda-conditions
  - {} == DummyHandler.CONFIG
4 + DummyHandler.CONFIG == {}
  |
```

## Accepted comparisons

Variable-first comparisons, comparisons between literals, chains, already ordered constants, and
effectful dictionary operands are accepted. The dictionary cases cover [a regression involving
side effects](https://github.com/astral-sh/ruff/issues/14761).

```py
UPPER_LIST == ["upper"]
DummyHandler.CONFIG == {}

compare == "yoda"
age == 42
compare == ("a", "b")
x == y
"yoda" == compare == 1
"yoda" == compare == someothervar
"yoda" == "yoda"
age == YODA
age < YODA
age <= YODA
YODA == YODA
age == JediOrder.YODA
(number - 100) > 0
SECONDS_IN_DAY == 60 * 60 * 24  # Error in 0.1.8
SomeClass().settings.SOME_CONSTANT_VALUE > (60 * 60)  # Error in 0.1.8

{"": print(1)} == print(2)
{0: 1, **print(2)} == print(4)
```
