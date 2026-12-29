{
    "data": [],
    **(  # Comment
        {  # Comment
            "count": 1 if include_count else {}}),
}

{
    "data": [],
    **(
        {
            "count": (a := 1),}),
}

{
    "data": [],
    **(
        {
            "count": (a := 1)
            }
    )
    ,
}

{
    "data": [],
    **(
        {
            "count": (a := 1),  # Comment
            }  # Comment
    ) # Comment
    ,
}

({
    "data": [],
    **(  # Comment
        (   # Comment
{ # Comment
            "count": (a := 1),  # Comment
        }  # Comment
            )
    ) # Comment
    ,
})

{
    "data": [],
    ** # Foo
    (  # Comment
        { "a": b,
          # Comment
          }
    ) ,
    c: 9,
}
