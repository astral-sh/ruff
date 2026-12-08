# `suspicious-sql-string-construction` (`S608`)

```toml
target-version = "py315"
lint.select = ["S608"]
```

## Single-line SQL construction

Interpolated or concatenated `SELECT` queries are reported for percent formatting, addition,
`.format`, and f-strings.

```py
# snapshot: suspicious-sql-string-construction
query1 = "SELECT %s FROM table" % (var,)  # bad
# snapshot: suspicious-sql-string-construction
query2 = "SELECT var FROM " + table
# snapshot: suspicious-sql-string-construction
query3 = "SELECT " + val + " FROM " + table
# snapshot: suspicious-sql-string-construction
query4 = "SELECT {} FROM table;".format(var)
# snapshot: suspicious-sql-string-construction
query5 = f"SELECT * FROM table WHERE var = {var}"
```

```snapshot
error[S608]: Possible SQL injection vector through string-based query construction
 --> src/mdtest_snippet.py:2:10
  |
2 | query1 = "SELECT %s FROM table" % (var,)  # bad
  |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[S608]: Possible SQL injection vector through string-based query construction
 --> src/mdtest_snippet.py:4:10
  |
4 | query2 = "SELECT var FROM " + table
  |          ^^^^^^^^^^^^^^^^^^^^^^^^^^


error[S608]: Possible SQL injection vector through string-based query construction
 --> src/mdtest_snippet.py:6:10
  |
6 | query3 = "SELECT " + val + " FROM " + table
  |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[S608]: Possible SQL injection vector through string-based query construction
 --> src/mdtest_snippet.py:8:10
  |
8 | query4 = "SELECT {} FROM table;".format(var)
  |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[S608]: Possible SQL injection vector through string-based query construction
  --> src/mdtest_snippet.py:10:10
   |
10 | query5 = f"SELECT * FROM table WHERE var = {var}"
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

The same constructions are checked for `DELETE` queries.

```py
# error: [suspicious-sql-string-construction] "Possible SQL injection vector through string-based query construction"
query6 = "DELETE FROM table WHERE var = %s" % (var,)
# error: [suspicious-sql-string-construction] "Possible SQL injection vector through string-based query construction"
query7 = "DELETE FROM table WHERE VAR = " + var
# error: [suspicious-sql-string-construction] "Possible SQL injection vector through string-based query construction"
query8 = "DELETE FROM " + table + "WHERE var = " + var
# error: [suspicious-sql-string-construction] "Possible SQL injection vector through string-based query construction"
query9 = "DELETE FROM table WHERE var = {}".format(var)
# error: [suspicious-sql-string-construction] "Possible SQL injection vector through string-based query construction"
query10 = f"DELETE FROM table WHERE var = {var}"
```

`INSERT INTO` queries are checked too.

```py
# error: [suspicious-sql-string-construction] "Possible SQL injection vector through string-based query construction"
query11 = "INSERT INTO table VALUES (%s)" % (var,)
# error: [suspicious-sql-string-construction] "Possible SQL injection vector through string-based query construction"
query12 = "INSERT INTO TABLE VALUES (" + var + ")"
# error: [suspicious-sql-string-construction] "Possible SQL injection vector through string-based query construction"
query13 = "INSERT INTO {} VALUES ({})".format(table, var)
# error: [suspicious-sql-string-construction] "Possible SQL injection vector through string-based query construction"
query14 = f"INSERT INTO {table} VALUES var = {var}"
```

`UPDATE` queries are also checked.

```py
# error: [suspicious-sql-string-construction] "Possible SQL injection vector through string-based query construction"
query15 = "UPDATE %s SET var = %s" % (table, var)
# error: [suspicious-sql-string-construction] "Possible SQL injection vector through string-based query construction"
query16 = "UPDATE " + table + " SET var = " + var
# error: [suspicious-sql-string-construction] "Possible SQL injection vector through string-based query construction"
query17 = "UPDATE {} SET var = {}".format(table, var)
# error: [suspicious-sql-string-construction] "Possible SQL injection vector through string-based query construction"
query18 = f"UPDATE {table} SET var = {var}"
```

SQL keyword matching is case insensitive.

```py
# error: [suspicious-sql-string-construction] "Possible SQL injection vector through string-based query construction"
query19 = "select %s from table" % (var,)
# error: [suspicious-sql-string-construction] "Possible SQL injection vector through string-based query construction"
query20 = "select var from " + table
# error: [suspicious-sql-string-construction] "Possible SQL injection vector through string-based query construction"
query21 = "select " + val + " from " + table
# error: [suspicious-sql-string-construction] "Possible SQL injection vector through string-based query construction"
query22 = "select {} from table;".format(var)
# error: [suspicious-sql-string-construction] "Possible SQL injection vector through string-based query construction"
query23 = f"select * from table where var = {var}"
# error: [suspicious-sql-string-construction] "Possible SQL injection vector through string-based query construction"
query24 = "delete from table where var = %s" % (var,)
# error: [suspicious-sql-string-construction] "Possible SQL injection vector through string-based query construction"
query25 = "delete from table where var = " + var
# error: [suspicious-sql-string-construction] "Possible SQL injection vector through string-based query construction"
query26 = "delete from " + table + "where var = " + var
# error: [suspicious-sql-string-construction] "Possible SQL injection vector through string-based query construction"
query27 = "delete from table where var = {}".format(var)
# error: [suspicious-sql-string-construction] "Possible SQL injection vector through string-based query construction"
query28 = f"delete from table where var = {var}"
# error: [suspicious-sql-string-construction] "Possible SQL injection vector through string-based query construction"
query29 = "insert into table values (%s)" % (var,)
# error: [suspicious-sql-string-construction] "Possible SQL injection vector through string-based query construction"
query30 = "insert into table values (" + var + ")"
# error: [suspicious-sql-string-construction] "Possible SQL injection vector through string-based query construction"
query31 = "insert into {} values ({})".format(table, var)
# error: [suspicious-sql-string-construction] "Possible SQL injection vector through string-based query construction"
query32 = f"insert into {table} values var = {var}"
# error: [suspicious-sql-string-construction] "Possible SQL injection vector through string-based query construction"
query33 = "update %s set var = %s" % (table, var)
# error: [suspicious-sql-string-construction] "Possible SQL injection vector through string-based query construction"
query34 = "update " + table + " set var = " + var
# error: [suspicious-sql-string-construction] "Possible SQL injection vector through string-based query construction"
query35 = "update {} set var = {}".format(table, var)
# error: [suspicious-sql-string-construction] "Possible SQL injection vector through string-based query construction"
query36 = f"update {table} set var = {var}"
```

## Multiline construction

Percent formatting, concatenation, `.format`, f-strings, and implicit concatenation retain their full multiline diagnostic ranges.

<!-- fmt:off -->

```py
def query37():
    # snapshot: suspicious-sql-string-construction
    return """
    SELECT *
    FROM table
    WHERE var = %s
    """ % var
```

```snapshot
error[S608]: Possible SQL injection vector through string-based query construction
 --> src/mdtest_snippet.py:3:12
  |
3 |       return """
  |  ____________^
4 | |     SELECT *
5 | |     FROM table
6 | |     WHERE var = %s
7 | |     """ % var
  | |_____________^
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
def query38():
    # snapshot: suspicious-sql-string-construction
    return """
    SELECT *
    FROM TABLE
    WHERE var =
    """ + var
```

```snapshot
error[S608]: Possible SQL injection vector through string-based query construction
  --> src/mdtest_snippet.py:10:12
   |
10 |       return """
   |  ____________^
11 | |     SELECT *
12 | |     FROM TABLE
13 | |     WHERE var =
14 | |     """ + var
   | |_____________^
```

<!-- fmt:on -->

```py
def query39():
    # snapshot: suspicious-sql-string-construction
    return """
    SELECT *
    FROM table
    WHERE var = {}
    """.format(var)
```

```snapshot
error[S608]: Possible SQL injection vector through string-based query construction
  --> src/mdtest_snippet.py:17:12
   |
17 |       return """
   |  ____________^
18 | |     SELECT *
19 | |     FROM table
20 | |     WHERE var = {}
21 | |     """.format(var)
   | |___________________^
```

```py
def query40():
    # snapshot: suspicious-sql-string-construction
    return f"""
    SELECT *
    FROM table
    WHERE var = {var}
    """
```

```snapshot
error[S608]: Possible SQL injection vector through string-based query construction
  --> src/mdtest_snippet.py:24:12
   |
24 |       return f"""
   |  ____________^
25 | |     SELECT *
26 | |     FROM table
27 | |     WHERE var = {var}
28 | |     """
   | |_______^
```

<!-- fmt:off -->

```py
def query41():
    return (
        # snapshot: suspicious-sql-string-construction
        "SELECT * "
        "FROM table "
        f"WHERE var = {var}"
    )
```

```snapshot
error[S608]: Possible SQL injection vector through string-based query construction
  --> src/mdtest_snippet.py:32:9
   |
32 | /         "SELECT * "
33 | |         "FROM table "
34 | |         f"WHERE var = {var}"
   | |____________________________^
```

<!-- fmt:on -->

## Cursor calls

Interpolated SQL is also reported when passed to a cursor. Constant and parameterized queries are accepted.

```py
# snapshot: suspicious-sql-string-construction
query42 = cursor.execute("SELECT * FROM table WHERE var = %s" % var)
```

```snapshot
error[S608]: Possible SQL injection vector through string-based query construction
 --> src/mdtest_snippet.py:2:26
  |
2 | query42 = cursor.execute("SELECT * FROM table WHERE var = %s" % var)
  |                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

```py
# error: 26 [suspicious-sql-string-construction] "Possible SQL injection vector through string-based query construction"
query43 = cursor.execute(f"SELECT * FROM table WHERE var = {var}")
# error: 26 [suspicious-sql-string-construction] "Possible SQL injection vector through string-based query construction"
query44 = cursor.execute("SELECT * FROM table WHERE var = {}".format(var))
```

```py
# snapshot: suspicious-sql-string-construction
query45 = cursor.executemany("SELECT * FROM table WHERE var = %s" % var, [])
```

```snapshot
error[S608]: Possible SQL injection vector through string-based query construction
 --> src/mdtest_snippet.py:8:30
  |
8 | query45 = cursor.executemany("SELECT * FROM table WHERE var = %s" % var, [])
  |                              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

```py
query = "SELECT * FROM table WHERE id = 1"
query = "DELETE FROM table WHERE id = 1"
query = "INSERT INTO table VALUES (1)"
query = "UPDATE table SET id = 1"
cursor.execute("SELECT * FROM table WHERE id = %s", var)
cursor.execute("SELECT * FROM table WHERE id = 1")
cursor.executemany("SELECT * FROM table WHERE id = %s", [var, var2])
```

## Additional SQL forms

`INSERT` without `INTO` and `REPLACE` are recognized. Non-SQL text and conditionals with only non-string branches are accepted; a conditional with a string branch is reported.

```py
# snapshot: suspicious-sql-string-construction
query46 = "INSERT table VALUES (%s)" % (var,)
```

```snapshot
error[S608]: Possible SQL injection vector through string-based query construction
 --> src/mdtest_snippet.py:2:11
  |
2 | query46 = "INSERT table VALUES (%s)" % (var,)
  |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

```py
# snapshot: suspicious-sql-string-construction
query47 = "REPLACE INTO table VALUES (%s)" % (var,)
```

```snapshot
error[S608]: Possible SQL injection vector through string-based query construction
 --> src/mdtest_snippet.py:4:11
  |
4 | query47 = "REPLACE INTO table VALUES (%s)" % (var,)
  |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

```py
# error: 11 [suspicious-sql-string-construction] "Possible SQL injection vector through string-based query construction"
query48 = "REPLACE table VALUES (%s)" % (var,)
query49 = (
    "Deselect something that is not SQL even though it has a ' from ' somewhere in %s."
    % "there"
)
["select colA from tableA"] + ["select colB from tableB"]
"SELECT * FROM " + (["table1"] if x > 0 else ["table2"])
```

```py
# snapshot: suspicious-sql-string-construction
"SELECT * FROM " + ("table1" if x > 0 else "table2")
```

```snapshot
error[S608]: Possible SQL injection vector through string-based query construction
  --> src/mdtest_snippet.py:14:1
   |
14 | "SELECT * FROM " + ("table1" if x > 0 else "table2")
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

```py
# snapshot: suspicious-sql-string-construction
"SELECT * FROM " + ("table1" if x > 0 else ["table2"])
```

```snapshot
error[S608]: Possible SQL injection vector through string-based query construction
  --> src/mdtest_snippet.py:16:1
   |
16 | "SELECT * FROM " + ("table1" if x > 0 else ["table2"])
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Multiline SQL matching

The SQL matcher recognizes keywords across line breaks and indentation ([#12044](https://github.com/astral-sh/ruff/issues/12044)).

```py
def query52():
    # snapshot: suspicious-sql-string-construction
    return f"""
SELECT {var}
    FROM bar
    """
```

```snapshot
error[S608]: Possible SQL injection vector through string-based query construction
 --> src/mdtest_snippet.py:3:12
  |
3 |       return f"""
  |  ____________^
4 | | SELECT {var}
5 | |     FROM bar
6 | |     """
  | |_______^
```

```py
def query53():
    # snapshot: suspicious-sql-string-construction
    return f"""
    SELECT
        {var}
    FROM bar
    """
```

```snapshot
error[S608]: Possible SQL injection vector through string-based query construction
  --> src/mdtest_snippet.py:9:12
   |
 9 |       return f"""
   |  ____________^
10 | |     SELECT
11 | |         {var}
12 | |     FROM bar
13 | |     """
   | |_______^
```

```py
def query54():
    # snapshot: suspicious-sql-string-construction
    return f"""
    SELECT {var}
    FROM
        bar
    """
```

```snapshot
error[S608]: Possible SQL injection vector through string-based query construction
  --> src/mdtest_snippet.py:16:12
   |
16 |       return f"""
   |  ____________^
17 | |     SELECT {var}
18 | |     FROM
19 | |         bar
20 | |     """
   | |_______^
```

```py
# snapshot: suspicious-sql-string-construction
query55 = f"""SELECT * FROM
{var}.table
"""
```

```snapshot
error[S608]: Possible SQL injection vector through string-based query construction
  --> src/mdtest_snippet.py:22:11
   |
22 |   query55 = f"""SELECT * FROM
   |  ___________^
23 | | {var}.table
24 | | """
   | |___^
```

```py
# snapshot: suspicious-sql-string-construction
query56 = f"""SELECT *
FROM {var}.table
"""
```

```snapshot
error[S608]: Possible SQL injection vector through string-based query construction
  --> src/mdtest_snippet.py:26:11
   |
26 |   query56 = f"""SELECT *
   |  ___________^
27 | | FROM {var}.table
28 | | """
   | |___^
```

```py
# snapshot: suspicious-sql-string-construction
query57 = f"""
SELECT *
FROM {var}.table
"""
```

```snapshot
error[S608]: Possible SQL injection vector through string-based query construction
  --> src/mdtest_snippet.py:30:11
   |
30 |   query57 = f"""
   |  ___________^
31 | | SELECT *
32 | | FROM {var}.table
33 | | """
   | |___^
```

```py
query57 = f"""
PRESELECT *
FROM {var}.table
"""
```

The escaped-newline form remains unhandled:

```py
# query58 = f"SELECT\
#  * FROM {var}.table"
```

## Subqueries

A multiline subquery with selected columns is still reported ([#15653](https://github.com/astral-sh/ruff/issues/15653)).

```py
# snapshot: suspicious-sql-string-construction
query59 = f"""
    SELECT *, foo
    FROM ({user_input}) raw
"""
```

```snapshot
error[S608]: Possible SQL injection vector through string-based query construction
 --> src/mdtest_snippet.py:2:11
  |
2 |   query59 = f"""
  |  ___________^
3 | |     SELECT *, foo
4 | |     FROM ({user_input}) raw
5 | | """
  | |___^
```

```py
# snapshot: suspicious-sql-string-construction
query60 = f"""
    SELECT *,
        foo
    FROM ({user_input}) raw
"""
```

```snapshot
error[S608]: Possible SQL injection vector through string-based query construction
  --> src/mdtest_snippet.py:7:11
   |
 7 |   query60 = f"""
   |  ___________^
 8 | |     SELECT *,
 9 | |         foo
10 | |     FROM ({user_input}) raw
11 | | """
   | |___^
```

## Expressionless and template strings

An expressionless f-string and template strings are accepted; an f-string containing template-string expressions is still checked ([#17967](https://github.com/astral-sh/ruff/issues/17967)).

```py
query61 = f"SELECT * FROM table"  # skip expressionless f-strings
query62 = t"SELECT * FROM table"
query63 = t"""
    SELECT *,
        foo
    FROM ({user_input}) raw
"""
```

<!-- fmt:off -->

```py
# snapshot: suspicious-sql-string-construction
query64 = f"update {t"{table}"} set var = {t"{var}"}"
```

```snapshot
error[S608]: Possible SQL injection vector through string-based query construction
 --> src/mdtest_snippet.py:9:11
  |
9 | query64 = f"update {t"{table}"} set var = {t"{var}"}"
  |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

<!-- fmt:on -->

```py
query65 = t"update {f'{table}'} set var = {f'{var}'}"
```
