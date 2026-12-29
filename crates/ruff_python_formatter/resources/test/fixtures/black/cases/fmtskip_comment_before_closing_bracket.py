# A comment on its own line after a `# fmt: skip` line, right before the closing
# bracket, was moved to the end of the skipped line. A `# type: ignore` moved
# there stops being a type comment, so that crashed.

x = (
    True  # fmt: skip
    # comment
)

x = [
    a,  # fmt: skip
    # comment
]

x = {
    "a": 1,  # fmt: skip
    # comment
}

f(
    a  # fmt: skip
    # comment
)


def f(
    a,  # fmt: skip
    # comment
):
    pass


if ((
    True  # fmt: skip
    # type: ignore
)):
    pass

x = [
    a,  # fmt: skip

    # comment
]

x = [
    a,  # fmt: skip
    # comment
    b,
]

x = (
    a  # fmt: skip
    # fmt: skip
)
