# Blank lines at the boundaries of a suppressed region

The top-level function ends before `# fmt: off`, so we insert the usual two blank lines
between the function and the directive.

```py
def func():
    pass
# fmt: off
x = 1
# fmt: on
```

```py {data-mdtest="snapshot"}
def func():
    pass


# fmt: off
x = 1
# fmt: on
```

Here the function itself is inside the suppressed region. We leave the assignment immediately
after `# fmt: on`.

```py
# fmt: off
def func():
    pass
# fmt: on
x = 1
```

Even a second top-level function can follow `# fmt: on` without a blank line.

```py
# fmt: off
def func():
    pass
# fmt: on
def func():
    pass
```

Two `# fmt: off` directives don’t nest. A single `# fmt: on` is enough to resume formatting.

```py
# fmt: off
def func():
    pass
# fmt: off
def func():
    pass


# fmt: on
def func():
    pass
# fmt: on
def func():
    pass
```

```py {data-mdtest="snapshot"}
# fmt: off
def func():
    pass
# fmt: off
def func():
    pass


# fmt: on
def func():
    pass


# fmt: on
def func():
    pass
```
