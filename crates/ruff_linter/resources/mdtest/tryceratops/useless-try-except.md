# `useless-try-except` (`TRY203`)

```toml
target-version = "py315"
lint.select = ["TRY203"]
```

## Immediate reraises

An exception handler that immediately reraises is reported.

```py
class MyException(Exception):
    pass

def bad():
    try:
        process()
    # snapshot: useless-try-except
    except Exception:
        raise
```

```snapshot
error[TRY203]: Remove exception handler; error is immediately re-raised
 --> src/mdtest_snippet.py:8:5
  |
8 | /     except Exception:
9 | |         raise
  | |_____________^
```

Statements after the raise are unreachable and do not make the handler useful.

```py
def bad():
    try:
        process()
    # snapshot: useless-try-except
    except Exception:
        raise
        print("this code is pointless!")
```

```snapshot
error[TRY203]: Remove exception handler; error is immediately re-raised
  --> src/mdtest_snippet.py:14:5
   |
14 | /     except Exception:
15 | |         raise
16 | |         print("this code is pointless!")
   | |________________________________________^
```

Comments are not statements; a bare handler that only reraises is reported.

```py
def bad():
    try:
        process()
    # snapshot: useless-try-except
    except:
        # I am a comment, not a statement!
        raise
```

```snapshot
error[TRY203]: Remove exception handler; error is immediately re-raised
  --> src/mdtest_snippet.py:21:5
   |
21 | /     except:
22 | |         # I am a comment, not a statement!
23 | |         raise
   | |_____________^
```

Repeated typed handlers and bound handlers are checked too.

```py
def bad():
    try:
        process()
    # error: 5 [useless-try-except] "Remove exception handler; error is immediately re-raised"
    except Exception:
        raise

def bad():
    try:
        process()
    # snapshot: useless-try-except
    except Exception as e:
        raise

def bad():
    try:
        process()
    # snapshot: useless-try-except
    except Exception as e:
        raise e
```

```snapshot
error[TRY203]: Remove exception handler; error is immediately re-raised
  --> src/mdtest_snippet.py:35:5
   |
35 | /     except Exception as e:
36 | |         raise
   | |_____________^


error[TRY203]: Remove exception handler; error is immediately re-raised
  --> src/mdtest_snippet.py:42:5
   |
42 | /     except Exception as e:
43 | |         raise e
   | |_______________^
```

When every handler immediately reraises, each handler is reported.

```py
def bad():
    try:
        process()
    # snapshot: useless-try-except
    except MyException:
        raise
    # error: 5 [useless-try-except] "Remove exception handler; error is immediately re-raised"
    except Exception:
        raise

def bad():
    try:
        process()
    # error: 5 [useless-try-except] "Remove exception handler; error is immediately re-raised"
    except MyException as e:
        raise e
    # error: 5 [useless-try-except] "Remove exception handler; error is immediately re-raised"
    except Exception as e:
        raise e

def bad():
    try:
        process()
    # error: 5 [useless-try-except] "Remove exception handler; error is immediately re-raised"
    except MyException as ex:
        raise ex
    # error: 5 [useless-try-except] "Remove exception handler; error is immediately re-raised"
    except Exception as e:
        raise e
```

```snapshot
error[TRY203]: Remove exception handler; error is immediately re-raised
  --> src/mdtest_snippet.py:48:5
   |
48 | /     except MyException:
49 | |         raise
   | |_____________^
```

An explicit cause or a different exception object changes the behavior and is accepted.

```py
def fine():
    try:
        process()
    except Exception as e:
        raise e from None

def fine():
    try:
        process()
    except Exception as e:
        raise e from Exception

def fine():
    try:
        process()
    except Exception as e:
        raise ex
```

Handlers with side effects or conditional raises are accepted. A try/finally without an exception handler is outside this check.

```py
def fine():
    try:
        process()
    except MyException:
        raise
    except Exception:
        print("bar")

def fine():
    try:
        process()
    except Exception:
        print("initiating rapid unscheduled disassembly of program")

def fine():
    try:
        process()
    except MyException:
        print("oh no!")
        raise

def fine():
    try:
        process()
    except Exception:
        if True:
            raise

def fine():
    try:
        process()
    finally:
        # I am a comment, not a statement!
        print("but i am a statement")
        raise

```
