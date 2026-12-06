# `flask-debug-true` (`S201`)

```toml
target-version = "py315"
lint.select = ["S201"]
```

## Flask debug mode

A Flask application is recognized through its constructor.

```py
from flask import Flask

app = Flask(__name__)


@app.route("/")
def main():
    raise
```

Running the application with `debug=True` is reported.

```py
# snapshot: flask-debug-true
app.run(debug=True)
```

```snapshot
error[S201]: Use of `debug=True` in Flask app detected
  --> src/mdtest_snippet.py:10:9
   |
10 | app.run(debug=True)
   |         ^^^^^^^^^^
```

Running without debug mode, or with it disabled, is accepted.

```py
app.run()
app.run(debug=False)
```

Unrelated receivers and a rebound application name are accepted.

```py
run()
run(debug=True)
run(debug)
foo.run(debug=True)
app = 1
app.run(debug=True)
```
