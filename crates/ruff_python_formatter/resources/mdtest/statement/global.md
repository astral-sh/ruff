# Global declarations

We split a long `global` declaration with backslashes. A trailing comment keeps the names
together so the comment stays on the line with `global`.

```py
def f():
    global x, y, z


def f():
    # leading comment
    global x, y, z # end-of-line comment
    # trailing comment


def f():
    global analyze_featuremap_layer, analyze_featuremapcompression_layer, analyze_latencies_post, analyze_motions_layer, analyze_size_model


def f():
    global analyze_featuremap_layer, analyze_featuremapcompression_layer, analyze_latencies_post, analyze_motions_layer, analyze_size_model  # end-of-line comment
```

```py {data-mdtest="snapshot"}
def f():
    global x, y, z


def f():
    # leading comment
    global x, y, z  # end-of-line comment
    # trailing comment


def f():
    global \
        analyze_featuremap_layer, \
        analyze_featuremapcompression_layer, \
        analyze_latencies_post, \
        analyze_motions_layer, \
        analyze_size_model


def f():
    global analyze_featuremap_layer, analyze_featuremapcompression_layer, analyze_latencies_post, analyze_motions_layer, analyze_size_model  # end-of-line comment
```
