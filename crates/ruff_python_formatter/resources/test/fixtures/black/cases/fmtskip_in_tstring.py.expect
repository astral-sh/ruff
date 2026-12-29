# `# fmt: skip` inside a t-string replacement field.
# The newline after `# fmt: skip` must stay intact so following tokens are not commented out.

x = t"{
    a+b  # fmt: skip
}"

x = t"{
    a+b
    # fmt: skip
}"

x = t"{a+b  # fmt: skip
}"

x = t"{
    a+b  # fmt: skip
    + c
}"

x = t"{
    [
        1+2,  # fmt: skip
        3+4,
    ]
}"

x = t"{
    a+b  # fmt: skip

    + c
}"

x = t"{
    # fmt: skip
    a+b
}"

x = t"{
    a+b  # fmt: skip
    !r:>10}"

x = t"{
    a+b  # fmt: skip
:10}"

x = t"{
    a+b  # fmt: skip
    =}"

x = t"{
    a+b
    # fmt: skip
    =}"

x = t"{val:{
    w+1  # fmt: skip
}}"

x = t"{f'{
    a+b  # fmt: skip
}'}"

x = t"{
    a+b  # fmt: skip
}"  # fmt: skip

x = t"{
    a+b
    # fmt: skip
}"  # fmt: skip

x = t"""{
    a  # fmt: skip
} and {
    b  # fmt: skip
}"""
