# `django-extra` (`S610`)

```toml
target-version = "py315"
lint.select = ["S610"]
```

## Django extra queries

Dynamic positional, `select`, and `where` arguments to Django’s `extra` query method are reported.

```py
from django.contrib.auth.models import User

# snapshot: django-extra
User.objects.filter(username="admin").extra(dict(could_be="insecure"))
# snapshot: django-extra
User.objects.filter(username="admin").extra(select=dict(could_be="insecure"))
# snapshot: django-extra
User.objects.filter(username="admin").extra(select={"test": "%secure" % "nos"})
# snapshot: django-extra
User.objects.filter(username="admin").extra(select={"test": "{}secure".format("nos")})
# snapshot: django-extra
User.objects.filter(username="admin").extra(where=["%secure" % "nos"])
# snapshot: django-extra
User.objects.filter(username="admin").extra(where=["{}secure".format("no")])
```

```snapshot
error[S610]: Use of Django `extra` can lead to SQL injection vulnerabilities
 --> src/mdtest_snippet.py:4:44
  |
4 | User.objects.filter(username="admin").extra(dict(could_be="insecure"))
  |                                            ^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[S610]: Use of Django `extra` can lead to SQL injection vulnerabilities
 --> src/mdtest_snippet.py:6:44
  |
6 | User.objects.filter(username="admin").extra(select=dict(could_be="insecure"))
  |                                            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[S610]: Use of Django `extra` can lead to SQL injection vulnerabilities
 --> src/mdtest_snippet.py:8:44
  |
8 | User.objects.filter(username="admin").extra(select={"test": "%secure" % "nos"})
  |                                            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[S610]: Use of Django `extra` can lead to SQL injection vulnerabilities
  --> src/mdtest_snippet.py:10:44
   |
10 | User.objects.filter(username="admin").extra(select={"test": "{}secure".format("nos")})
   |                                            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[S610]: Use of Django `extra` can lead to SQL injection vulnerabilities
  --> src/mdtest_snippet.py:12:44
   |
12 | User.objects.filter(username="admin").extra(where=["%secure" % "nos"])
   |                                            ^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[S610]: Use of Django `extra` can lead to SQL injection vulnerabilities
  --> src/mdtest_snippet.py:14:44
   |
14 | User.objects.filter(username="admin").extra(where=["{}secure".format("no")])
   |                                            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Variables and collections containing dynamic expressions are checked too.

```py
query = '"username") AS "username", * FROM "auth_user" WHERE 1=1 OR "username"=? --'
# snapshot: django-extra
User.objects.filter(username="admin").extra(select={"test": query})

where_var = ["1=1) OR 1=1 AND (1=1"]
# snapshot: django-extra
User.objects.filter(username="admin").extra(where=where_var)

where_str = "1=1) OR 1=1 AND (1=1"
# snapshot: django-extra
User.objects.filter(username="admin").extra(where=[where_str])
```

```snapshot
error[S610]: Use of Django `extra` can lead to SQL injection vulnerabilities
  --> src/mdtest_snippet.py:17:44
   |
17 | User.objects.filter(username="admin").extra(select={"test": query})
   |                                            ^^^^^^^^^^^^^^^^^^^^^^^^


error[S610]: Use of Django `extra` can lead to SQL injection vulnerabilities
  --> src/mdtest_snippet.py:21:44
   |
21 | User.objects.filter(username="admin").extra(where=where_var)
   |                                            ^^^^^^^^^^^^^^^^^


error[S610]: Use of Django `extra` can lead to SQL injection vulnerabilities
  --> src/mdtest_snippet.py:25:44
   |
25 | User.objects.filter(username="admin").extra(where=[where_str])
   |                                            ^^^^^^^^^^^^^^^^^^^
```

Dynamic `tables` arguments are reported, including chained calls.

```py
tables_var = ['django_content_type" WHERE "auth_user"."username"="admin']
# snapshot: django-extra
User.objects.all().extra(tables=tables_var).distinct()

tables_str = 'django_content_type" WHERE "auth_user"."username"="admin'
# snapshot: django-extra
User.objects.all().extra(tables=[tables_str]).distinct()
```

```snapshot
error[S610]: Use of Django `extra` can lead to SQL injection vulnerabilities
  --> src/mdtest_snippet.py:28:25
   |
28 | User.objects.all().extra(tables=tables_var).distinct()
   |                         ^^^^^^^^^^^^^^^^^^^


error[S610]: Use of Django `extra` can lead to SQL injection vulnerabilities
  --> src/mdtest_snippet.py:32:25
   |
32 | User.objects.all().extra(tables=[tables_str]).distinct()
   |                         ^^^^^^^^^^^^^^^^^^^^^
```

Literal query fragments are accepted.

```py
User.objects.filter(username="admin").extra(
    select={"test": "secure"}, where=["secure"], tables=["secure"]
)
User.objects.filter(username="admin").extra({"test": "secure"})
User.objects.filter(username="admin").extra(select={"test": "secure"})
User.objects.filter(username="admin").extra(where=["secure"])
```
