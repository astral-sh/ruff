# Quote style

```toml
magic-trailing-comma = "ignore"

[[case]]
name = "single"
quote-style = "single"

[[case]]
name = "double"
quote-style = "double"

[[case]]
name = "preserve"
quote-style = "preserve"
```

By default, the trailing comma forces this call onto multiple lines. With
`magic-trailing-comma = "ignore"`, Ruff removes the comma in all three cases.
Only `double` changes the quotes.

```py
print('hello',)
```

```py {data-mdtest="snapshot"}
# --- single, preserve
print('hello')

# --- double
print("hello")
```

With double quotes in the input, only `single` changes the call.

```py
print("hello")
```

```py {data-mdtest="snapshot"}
# --- single
print('hello')
```

Ruff avoids introducing an escape for the apostrophe, even when single quotes are preferred.

```py
print("it's me",)
```

```py {data-mdtest="snapshot"}
print("it's me")
```

The same applies to a double quote inside a single-quoted string.

```py
print('Say "hello"')
```
