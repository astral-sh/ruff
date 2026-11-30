# A single aliased member is not split, so the trailing comma is respected.
from glob import (
    glob as g,
)

# A statement without aliases is not split, so the trailing comma is respected.
from sys import (
    argv,
    stderr,
)

# Split into one statement per aliased member, so the trailing comma is ignored.
from aws_cdk import (
    NestedStack,
    aws_ecr as ecr,
    aws_ecs as ecs,
    aws_events as events,
    aws_events_targets as targets,
    aws_iam as iam,
    aws_logs as logs,
)

# Multiple non-aliased members keep the trailing comma when split from aliases.
from m import (a, b, c as d,)

# Only one plain name remains after deduplication.
from n import (a, a, c as d,)
