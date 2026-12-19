# Blank lines at the boundaries of a suppressed region

We can insert blank lines before `# fmt: off`. We leave the spacing after `# fmt: on` alone
here.

```py
def func():
    pass
# fmt: off
x = 1
# fmt: on
```

```snapshot
def func():
    pass


# fmt: off
x = 1
# fmt: on
```

```py
# fmt: off
def func():
    pass
# fmt: on
x = 1
```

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

```snapshot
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
