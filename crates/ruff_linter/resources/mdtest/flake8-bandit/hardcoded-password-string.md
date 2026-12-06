# `hardcoded-password-string` (`S105`)

```toml
target-version = "py315"
lint.select = ["S105"]
```

## Class passwords

A nonempty hardcoded value assigned to a password-like class attribute is reported. Reusing that
value is accepted.

```py
class MyClass:
    # snapshot: hardcoded-password-string
    password = "s3cr3t"
    safe = password
```

```snapshot
error[S105]: Possible hardcoded password assigned to: "password"
 --> src/mdtest_snippet.py:3:16
  |
3 |     password = "s3cr3t"
  |                ^^^^^^^^
```

Assignments to password-like attributes are checked for each recognized spelling.

```py
# snapshot: hardcoded-password-string
MyClass.password = "s3cr3t"
# error: [hardcoded-password-string] "Possible hardcoded password assigned to: "_pass""
MyClass._pass = "s3cr3t"
# error: [hardcoded-password-string] "Possible hardcoded password assigned to: "passwd""
MyClass.passwd = "s3cr3t"
# error: [hardcoded-password-string] "Possible hardcoded password assigned to: "pwd""
MyClass.pwd = "s3cr3t"
# error: [hardcoded-password-string] "Possible hardcoded password assigned to: "secret""
MyClass.secret = "s3cr3t"
# error: [hardcoded-password-string] "Possible hardcoded password assigned to: "token""
MyClass.token = "s3cr3t"
# error: [hardcoded-password-string] "Possible hardcoded password assigned to: "secrete""
MyClass.secrete = "s3cr3t"
```

```snapshot
error[S105]: Possible hardcoded password assigned to: "password"
 --> src/mdtest_snippet.py:6:20
  |
6 | MyClass.password = "s3cr3t"
  |                    ^^^^^^^^
```

## Assignments and comparisons

```py
d = {}
```

Non-password names, empty values, and non-string values are accepted.

```py
safe = "s3cr3t"
password = True
password = safe
password = ""
password is True
password == 1
d["safe"] = "s3cr3t"
```

Nonempty literals assigned to password-like names are reported.

```py
# error: 12 [hardcoded-password-string] "Possible hardcoded password assigned to: "password""
password = "s3cr3t"
# snapshot: hardcoded-password-string
_pass = "s3cr3t"
```

```snapshot
error[S105]: Possible hardcoded password assigned to: "_pass"
  --> src/mdtest_snippet.py:12:9
   |
12 | _pass = "s3cr3t"
   |         ^^^^^^^^
```

```py
# error: 10 [hardcoded-password-string] "Possible hardcoded password assigned to: "passwd""
passwd = "s3cr3t"
# error: 7 [hardcoded-password-string] "Possible hardcoded password assigned to: "pwd""
pwd = "s3cr3t"
# error: 10 [hardcoded-password-string] "Possible hardcoded password assigned to: "secret""
secret = "s3cr3t"
# error: 9 [hardcoded-password-string] "Possible hardcoded password assigned to: "token""
token = "s3cr3t"
# error: 11 [hardcoded-password-string] "Possible hardcoded password assigned to: "secrete""
secrete = "s3cr3t"
# error: 19 [hardcoded-password-string] "Possible hardcoded password assigned to: "password""
safe = password = "s3cr3t"
```

```py
# snapshot: hardcoded-password-string
password = safe = "s3cr3t"
```

```snapshot
error[S105]: Possible hardcoded password assigned to: "password"
  --> src/mdtest_snippet.py:26:19
   |
26 | password = safe = "s3cr3t"
   |                   ^^^^^^^^
```

```py
# error: 12 [hardcoded-password-string] "Possible hardcoded password assigned to: "PASSWORD""
PASSWORD = "s3cr3t"
# error: 12 [hardcoded-password-string] "Possible hardcoded password assigned to: "PassWord""
PassWord = "s3cr3t"
```

```py
# snapshot: hardcoded-password-string
password: str = "s3cr3t"
```

```snapshot
error[S105]: Possible hardcoded password assigned to: "password"
  --> src/mdtest_snippet.py:32:17
   |
32 | password: str = "s3cr3t"
   |                 ^^^^^^^^
```

```py
# error: 19 [hardcoded-password-string] "Possible hardcoded password assigned to: "password""
password: Final = "s3cr3t"
# error: 17 [hardcoded-password-string] "Possible hardcoded password assigned to: "password""
d["password"] = "s3cr3t"
```

Password-like dictionary keys are checked too.

```py
# snapshot: hardcoded-password-string
d["pass"] = "s3cr3t"
```

```snapshot
error[S105]: Possible hardcoded password assigned to: "pass"
  --> src/mdtest_snippet.py:38:13
   |
38 | d["pass"] = "s3cr3t"
   |             ^^^^^^^^
```

```py
# error: 15 [hardcoded-password-string] "Possible hardcoded password assigned to: "passwd""
d["passwd"] = "s3cr3t"
# error: 12 [hardcoded-password-string] "Possible hardcoded password assigned to: "pwd""
d["pwd"] = "s3cr3t"
# error: 15 [hardcoded-password-string] "Possible hardcoded password assigned to: "secret""
d["secret"] = "s3cr3t"
# error: 14 [hardcoded-password-string] "Possible hardcoded password assigned to: "token""
d["token"] = "s3cr3t"
# error: 16 [hardcoded-password-string] "Possible hardcoded password assigned to: "secrete""
d["secrete"] = "s3cr3t"
# error: 24 [hardcoded-password-string] "Possible hardcoded password assigned to: "password""
safe = d["password"] = "s3cr3t"
```

```py
# snapshot: hardcoded-password-string
d["password"] = safe = "s3cr3t"
```

```snapshot
error[S105]: Possible hardcoded password assigned to: "password"
  --> src/mdtest_snippet.py:52:24
   |
52 | d["password"] = safe = "s3cr3t"
   |                        ^^^^^^^^
```

Comparisons against hardcoded values are reported.

```py
# snapshot: hardcoded-password-string
password == "s3cr3t"
```

```snapshot
error[S105]: Possible hardcoded password assigned to: "password"
  --> src/mdtest_snippet.py:54:13
   |
54 | password == "s3cr3t"
   |             ^^^^^^^^
```

```py
# error: 10 [hardcoded-password-string] "Possible hardcoded password assigned to: "_pass""
_pass == "s3cr3t"
# error: 11 [hardcoded-password-string] "Possible hardcoded password assigned to: "passwd""
passwd == "s3cr3t"
# error: 8 [hardcoded-password-string] "Possible hardcoded password assigned to: "pwd""
pwd == "s3cr3t"
# error: 11 [hardcoded-password-string] "Possible hardcoded password assigned to: "secret""
secret == "s3cr3t"
# error: 10 [hardcoded-password-string] "Possible hardcoded password assigned to: "token""
token == "s3cr3t"
# error: 12 [hardcoded-password-string] "Possible hardcoded password assigned to: "secrete""
secrete == "s3cr3t"
```

```py
# snapshot: hardcoded-password-string
password == safe == "s3cr3t"
```

```snapshot
error[S105]: Possible hardcoded password assigned to: "password"
  --> src/mdtest_snippet.py:68:21
   |
68 | password == safe == "s3cr3t"
   |                     ^^^^^^^^
```

Unrelated words and empty plural names are accepted.

```py
passed_msg = "You have passed!"
compassion = "Please don't match!"
impassable = "You shall not pass!"
passwords = ""
PASSWORDS = ""
passphrases = ""
PassPhrases = ""
tokens = ""
secrets = ""
```

## Escaped password strings

Escaped newline, tab, and carriage-return characters do not hide a hardcoded password comparison.

```py
# snapshot: hardcoded-password-string
if token == "1\n2":
    pass
```

```snapshot
error[S105]: Possible hardcoded password assigned to: "token"
 --> src/mdtest_snippet.py:2:13
  |
2 | if token == "1\n2":
  |             ^^^^^^
```

```py
# error: 13 [hardcoded-password-string]
if token == "3\t4":
    pass

# error: 13 [hardcoded-password-string]
if token == "5\r6":
    pass
```
