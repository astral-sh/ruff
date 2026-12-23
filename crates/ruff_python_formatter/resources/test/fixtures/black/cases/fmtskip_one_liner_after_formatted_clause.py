# `# fmt: skip` on a later one-line semicolon-separated clause must only skip
# that clause, not earlier clauses of the same compound statement.
if a==1:
    x=1
else: y=2; z=3  # fmt: skip
if a==1:
    x=1
else: a; b  # fmt: skip
if a==1:
    x=1
elif b==2: y=2; z=3  # fmt: skip
else:
    w=4
if a:  # fmt: skip
    x=1
else: y=2; z=3  # fmt: skip
if a==1: x=1
else: y=2; z=3  # fmt: skip
if a==1: x=1; y=2
else: a; b  # fmt: skip
if a==1:
    # fmt: off
    x=1
    # fmt: on
else: y=2; z=3  # fmt: skip
if a==1:
    x=1
# comment before else
else: y=2; z=3  # fmt: skip
for i in r:
    x=1
else: y=2; z=3  # fmt: skip
for i in r:  # fmt: skip
    x=1
else: y=2; z=3  # fmt: skip
while a==1:
    x=1
else: y=2; z=3  # fmt: skip
while a==1:  # fmt: skip
    x=1
else: y=2; z=3  # fmt: skip
try:
    x=1
except E:  # fmt: skip
    y=2
else: a=1; b=2  # fmt: skip
try:
    x=1
except E:
    y=2
finally: a=1; b=2  # fmt: skip


def f():
    if a==1:
        x=1  # fmt: skip
    else: y=2; z=3  # fmt: skip
    if a==1:
        x=1
        # trailing comment in if
    else: y=2; z=3  # fmt: skip
    if a==1:
        x=1
    # indented comment before else
    else: y=2; z=3  # fmt: skip
    if a==1:
        x=1
    # fmt: off
    # comment-only block before else
    # fmt: on
    else: y=2; z=3  # fmt: skip
    if a==1:
        x=1
    elif (
        b==2
    ): y=3; z=4  # fmt: skip


async def g():
    async for i in r:
        x=1
    else: y=2; z=3  # fmt: skip
    async for i in r:  # fmt: skip
        x=1
    else: y=2; z=3  # fmt: skip
