if True:
    x = 1; import foo5


if True:
    x = 1; \
         import foo6

if True:
    x = 1 \
        ; import foo7

if True:
    x = 1; \
        import foo10; \
    x = 1

if True:
    x = 1 \
        ;import foo11 \
        ;x = 1

if True:
    x = 1; \
        \
        import foo12

if True:
    x = 1; \
\
    import foo13


if True:
    x = 1; \
    #    \
    import foo14

# Continuation, but not as the last content in the file.
x = 1; \
import foo15

# Continuation, followed by end-of-file. (Removing `import foo` would cause a syntax
# error.)
x = 1; \
import foo16