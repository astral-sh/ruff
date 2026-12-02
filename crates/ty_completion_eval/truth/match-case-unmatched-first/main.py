from typing import Literal


def f(status: Literal["ok", "warn", "error"]):
    match status:
        case "ok":
            pass
        case <CURSOR: "warn">
