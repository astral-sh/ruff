# `shebang-missing-python` (`EXE003`)

```toml
target-version = "py315"
lint.select = ["EXE003"]
```

## uv commands in shebangs

`uv run` is accepted with command-line options, including options between `uv` and `run`.

```py
#!/usr/bin/env -S uv run
print("hello world")

#!/usr/bin/env uv --offline run
print("offline")

#!/usr/bin/env uv --color=auto run
print("color")

#!/usr/bin/env uv --quiet run --script
print("quiet run script")
```

`uv tool run` and `uvx` are accepted as well; `uvx` can take options.

```py

#!/usr/bin/env uv tool run
print("uv tool")

#!/usr/bin/env uvx
print("uvx")

#!/usr/bin/env uvx --quiet
print("uvx quiet")
```

A command that merely contains parts of `uv run` is not accepted.

```py
# snapshot: shebang-missing-python
#!/usr/bin/env uv_not_really_run
print("this should fail")

```

```snapshot
error[EXE003]: Shebang should contain `python`, `pytest`, or `uv run`
  --> src/mdtest_snippet.py:22:1
   |
22 | #!/usr/bin/env uv_not_really_run
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## uv tool run as the first directive

The `env -S` form can pass a complete tool invocation to `uv tool run`.

```py
#!/usr/bin/env -S uv tool run ruff check --isolated --select EXE003
print("hello world")

```

## uvx as the first directive

`uvx` is accepted in the corresponding `env -S` form.

```py
#!/usr/bin/env -S uvx ruff check --isolated --select EXE003
print("hello world")

```
