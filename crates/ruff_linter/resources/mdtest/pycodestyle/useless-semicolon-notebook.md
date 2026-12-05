# `useless-semicolon` (`E703`) in notebooks

```toml
target-version = "py315"
lint.select = ["E703"]
```

## Final expressions and nested statements

A semicolon on a cell's final expression suppresses its displayed result and is accepted. Semicolons on earlier expressions or nested statements are unnecessary and have safe fixes. Comments and blank lines after the final expression do not change that behavior.

`semicolons.ipynb`:

```ipynb
{
 "cells": [
  {
   "cell_type": "code",
   "execution_count": 1,
   "id": "33faf7ad-a3fd-4ac4-a0c3-52e507ed49df",
   "metadata": {},
   "outputs": [],
   "source": [
    "x = 1"
   ]
  },
  {
   "cell_type": "code",
   "execution_count": 2,
   "id": "481fb4bf-c1b9-47da-927f-3cfdfe4b49ec",
   "metadata": {},
   "outputs": [],
   "source": [
    "# Simple case\n",
    "x;"
   ]
  },
  {
   "cell_type": "code",
   "execution_count": 3,
   "id": "2f0c65a5-0a0e-4080-afce-5a8ed0d706df",
   "metadata": {},
   "outputs": [],
   "source": [
    "# Only skip the last expression\n",
    "# snapshot: useless-semicolon\n",
    "x;  # E703\n",
    "x;"
   ]
  },
  {
   "cell_type": "code",
   "execution_count": 4,
   "id": "5a3fd75d-26d9-44f7-b013-1684aabfd0ae",
   "metadata": {},
   "outputs": [],
   "source": [
    "# Nested expressions isn't relevant\n",
    "if True:\n",
    "    # snapshot: useless-semicolon\n",
    "    x;"
   ]
  },
  {
   "cell_type": "code",
   "execution_count": 5,
   "id": "05eab5b9-e2ba-4954-8ef3-b035a79573fe",
   "metadata": {},
   "outputs": [],
   "source": [
    "# Semicolons with multiple expressions\n",
    "x; x;"
   ]
  },
  {
   "cell_type": "code",
   "execution_count": 6,
   "id": "9cbbddc5-83fc-4fdb-81ab-53a3912ae898",
   "metadata": {},
   "outputs": [],
   "source": [
    "# Comments, newlines and whitespace\n",
    "x; # comment\n",
    "\n",
    "# another comment"
   ]
  }
 ],
 "metadata": {
  "kernelspec": {
   "display_name": "Python (ruff-playground)",
   "language": "python",
   "name": "ruff-playground"
  },
  "language_info": {
   "codemirror_mode": {
    "name": "ipython",
    "version": 3
   },
   "file_extension": ".py",
   "mimetype": "text/x-python",
   "name": "python",
   "nbconvert_exporter": "python",
   "pygments_lexer": "ipython3",
   "version": "3.11.3"
  }
 },
 "nbformat": 4,
 "nbformat_minor": 5
}
```

```snapshot
error[E703]: Statement ends with an unnecessary semicolon
 --> src/semicolons.ipynb:cell 3:3:2
  |
3 | x;  # E703
  |  ^
help: Remove unnecessary semicolon
 ::: cell 3
  |
2 | # snapshot: useless-semicolon
  - x;  # E703
3 + x  # E703
4 | x;
  |


error[E703]: Statement ends with an unnecessary semicolon
 --> src/semicolons.ipynb:cell 4:4:6
  |
4 |     x;
  |      ^
help: Remove unnecessary semicolon
 ::: cell 4
  |
3 |     # snapshot: useless-semicolon
  -     x;
4 +     x
  |
```
