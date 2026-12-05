from typing import Literal

Status = Literal["ok", "warn", "error"]


def earlier_case(status: Status):
    match status:
        case "ok":
            pass
        case <CURSOR: "warn">:
            pass


def earlier_alternative(status: Status):
    match status:
        case "ok":
            pass
        case "warn" | <CURSOR: "error">:
            pass


def inside_string(status: Status):
    match status:
        case "ok":
            pass
        case "<CURSOR: warn>":
            pass


def guarded_case(status: Status, flag: bool):
    match status:
        case "ok" if flag:
            pass
        case <CURSOR: "ok">:
            pass


def bool_values(flag: bool):
    match flag:
        case False:
            pass
        case <CURSOR: True>:
            pass
