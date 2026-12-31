# Keeping trailing commas when a group expands

With `magic-trailing-comma = "ignore-but-keep-when-expanded"` a trailing comma no longer forces a
group to expand, but the comma is still emitted when the group expands for another reason. This
keeps line-wrapped output compatible with `missing-trailing-comma` (COM812).

```toml
[[case]]
name = "ignore-but-keep"
magic-trailing-comma = "ignore-but-keep-when-expanded"
```

## Single argument call

The call does not fit on one line, so it expands and gets a trailing comma.

```py
async def fetch(client, workspace_id, project_id, doc_id):
    response = await client.get(
        f"/workspaces/{workspace_id}/projects/{project_id}/documents/{doc_id}",
    )
    return response
```

## Arguments on one indented line

The arguments fit next to each other on the indented line but the call itself does not fit on
one line, so the trailing comma is added.

```py
result = some_long_function_name(first_argument, second_argument, third_argument, fourth_argument)
```

```py {data-mdtest="snapshot"}
result = some_long_function_name(
    first_argument, second_argument, third_argument, fourth_argument,
)
```

## Trailing commas no longer force expansion

An import with a trailing comma fits on one line, so it is folded.

```py
from my_package import (
    could_fit_one_line,
)
```

```py {data-mdtest="snapshot"}
from my_package import could_fit_one_line
```
