# Hugging must not depend on whether the inner body happens to fit within the
# line length when the body contains a magic trailing comma that forces it to
# split anyway.
AAAAAAAAAAAAAAAAA = {
    aaaaaaaaaaaaaa: bbbbbbbbbbbbbbbbbbbbbb([
        ddddddddddd.rrrrrrr(
            yyyyyy,
            zzzzzzzzz=zzzzzzzzz,
        )
        for yyyyyy in ______________X
    ])
    for aaaaaaaaaaaaaa in BBBBBBBBBBB
}

BBBBBBBBBBBBBBBBB = {
    bbbbbbbbbbbbbb: cccccccccccccccccccccc([
        eeeeeeeeeee.sssssss(
            yyyyyy,
            zzzzzzzzz=zzzzzzzzz,
        )
        for yyyyyy in ______________
    ])
    for bbbbbbbbbbbbbb in CCCCCCCCCCC
}
