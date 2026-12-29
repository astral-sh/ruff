# `django-raw-sql` (`S611`)

```toml
target-version = "py315"
lint.select = ["S611"]
```

## Raw SQL expressions

A literal SQL fragment passed to `RawSQL` is accepted; dynamically constructed SQL is reported.

```py
from django.db.models.expressions import RawSQL
from django.contrib.auth.models import User

User.objects.annotate(val=RawSQL("secure", []))
# snapshot: django-raw-sql
User.objects.annotate(val=RawSQL("%secure" % "nos", []))
# error: [django-raw-sql] "Use of `RawSQL` can lead to SQL injection vulnerabilities"
User.objects.annotate(val=RawSQL("{}secure".format("no"), []))
```

```snapshot
error[S611]: Use of `RawSQL` can lead to SQL injection vulnerabilities
 --> src/mdtest_snippet.py:6:27
  |
6 | User.objects.annotate(val=RawSQL("%secure" % "nos", []))
  |                           ^^^^^^
```

SQL supplied through a variable is checked, including a continued string literal.

```py
raw = '"username") AS "val" FROM "auth_user" WHERE "username"="admin" --'
# error: [django-raw-sql] "Use of `RawSQL` can lead to SQL injection vulnerabilities"
User.objects.annotate(val=RawSQL(raw, []))
```

<!-- fmt:off -->

```py
raw = '"username") AS "val" FROM "auth_user"' \
      ' WHERE "username"="admin" OR 1=%s --'
```

<!-- fmt:on -->

```py
# error: [django-raw-sql] "Use of `RawSQL` can lead to SQL injection vulnerabilities"
User.objects.annotate(val=RawSQL(raw, [0]))
```

A dynamic `sql` keyword argument is reported in either keyword order.

```py
# error: [django-raw-sql] "Use of `RawSQL` can lead to SQL injection vulnerabilities"
User.objects.annotate(val=RawSQL(sql="{}secure".format("no"), params=[]))
# error: [django-raw-sql] "Use of `RawSQL` can lead to SQL injection vulnerabilities"
User.objects.annotate(val=RawSQL(params=[], sql="{}secure".format("no")))
```
