x = t"This is a long template string with an interpolation near the end of it {value + other_value} done"

call(t"{x['a']}" t"b")
call(t"{x["a"]}" t"b")
call(t"{x["a"]}{y['b']}" t"c")
