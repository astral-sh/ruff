# Nonlocal declarations

We split a long `nonlocal` declaration with backslashes. A trailing comment keeps the names
together so the comment stays on the line with `nonlocal`.

```py
def f():
    nonlocal x, y, z


def f():
    # leading comment
    nonlocal x, y, z # end-of-line comment
    # trailing comment


def f():
    nonlocal analyze_featuremap_layer, analyze_featuremapcompression_layer, analyze_latencies_post, analyze_motions_layer, analyze_size_model


def f():
    nonlocal analyze_featuremap_layer, analyze_featuremapcompression_layer, analyze_latencies_post, analyze_motions_layer, analyze_size_model  # end-of-line comment
```

```py {data-mdtest="snapshot"}
def f():
    nonlocal x, y, z


def f():
    # leading comment
    nonlocal x, y, z  # end-of-line comment
    # trailing comment


def f():
    nonlocal \
        analyze_featuremap_layer, \
        analyze_featuremapcompression_layer, \
        analyze_latencies_post, \
        analyze_motions_layer, \
        analyze_size_model


def f():
    nonlocal analyze_featuremap_layer, analyze_featuremapcompression_layer, analyze_latencies_post, analyze_motions_layer, analyze_size_model  # end-of-line comment
```
