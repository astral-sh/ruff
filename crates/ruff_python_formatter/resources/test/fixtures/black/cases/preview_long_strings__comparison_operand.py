def check_member():
    assert (
        b"RuntimeError: zasnvkdifnb2rnf cannot be abcdefgh with a "
        b"bjbkjdf dfsdf of asdfasdfs"
    ) in proc.stderr


def check_nonmember():
    assert (
        "the process could not open the requested file because "
        "the parent directory does not exist"
    ) not in message


def check_short():
    assert ("not " "found") in message
