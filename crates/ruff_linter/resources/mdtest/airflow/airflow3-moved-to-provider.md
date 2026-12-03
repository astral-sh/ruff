# `airflow3-moved-to-provider` (`AIR302`)

```toml
target-version = "py315"
lint.select = ["AIR302"]
```

## Amazon

Amazon S3 hooks and helpers moved to the Amazon provider.

```py
from __future__ import annotations

from airflow.hooks.S3_hook import (
    S3Hook,
    provide_bucket_name,
)
from airflow.operators.gcs_to_s3 import GCSToS3Operator
from airflow.operators.google_api_to_s3_transfer import GoogleApiToS3Operator
from airflow.operators.redshift_to_s3_operator import RedshiftToS3Operator
from airflow.operators.s3_file_transform_operator import S3FileTransformOperator
from airflow.operators.s3_to_redshift_operator import S3ToRedshiftOperator
from airflow.sensors.s3_key_sensor import S3KeySensor

# snapshot: airflow3-moved-to-provider
S3Hook()
# snapshot: airflow3-moved-to-provider
provide_bucket_name()

```

```snapshot
error[AIR302]: `airflow.hooks.S3_hook.S3Hook` is moved into `amazon` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:15:1
   |
15 | S3Hook()
   | ^^^^^^
help: Install `apache-airflow-providers-amazon>=1.0.0` and use `S3Hook` from `airflow.providers.amazon.aws.hooks.s3` instead.
   |
3  | from airflow.hooks.S3_hook import (
   -     S3Hook,
4  |     provide_bucket_name,
--------------------------------------------------------------------------------
11 | from airflow.sensors.s3_key_sensor import S3KeySensor
12 + from airflow.providers.amazon.aws.hooks.s3 import S3Hook
13 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.hooks.S3_hook.provide_bucket_name` is moved into `amazon` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:17:1
   |
17 | provide_bucket_name()
   | ^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-amazon>=1.0.0` and use `provide_bucket_name` from `airflow.providers.amazon.aws.hooks.s3` instead.
   |
4  |     S3Hook,
   -     provide_bucket_name,
5  | )
--------------------------------------------------------------------------------
11 | from airflow.sensors.s3_key_sensor import S3KeySensor
12 + from airflow.providers.amazon.aws.hooks.s3 import provide_bucket_name
13 |
   |
note: This is an unsafe fix and may change runtime behavior
```

The same provider supplies the S3 transfer operators and sensor.

```py
# snapshot: airflow3-moved-to-provider
GCSToS3Operator()
# snapshot: airflow3-moved-to-provider
GoogleApiToS3Operator()
# snapshot: airflow3-moved-to-provider
RedshiftToS3Operator()
# snapshot: airflow3-moved-to-provider
S3FileTransformOperator()
# snapshot: airflow3-moved-to-provider
S3ToRedshiftOperator()
# snapshot: airflow3-moved-to-provider
S3KeySensor()

```

```snapshot
error[AIR302]: `airflow.operators.gcs_to_s3.GCSToS3Operator` is moved into `amazon` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:20:1
   |
20 | GCSToS3Operator()
   | ^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-amazon>=1.0.0` and use `GCSToS3Operator` from `airflow.providers.amazon.aws.transfers.gcs_to_s3` instead.
   |
6  | )
   - from airflow.operators.gcs_to_s3 import GCSToS3Operator
7  | from airflow.operators.google_api_to_s3_transfer import GoogleApiToS3Operator
--------------------------------------------------------------------------------
11 | from airflow.sensors.s3_key_sensor import S3KeySensor
12 + from airflow.providers.amazon.aws.transfers.gcs_to_s3 import GCSToS3Operator
13 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.google_api_to_s3_transfer.GoogleApiToS3Operator` is moved into `amazon` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:22:1
   |
22 | GoogleApiToS3Operator()
   | ^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-amazon>=1.0.0` and use `GoogleApiToS3Operator` from `airflow.providers.amazon.aws.transfers.google_api_to_s3` instead.
   |
7  | from airflow.operators.gcs_to_s3 import GCSToS3Operator
   - from airflow.operators.google_api_to_s3_transfer import GoogleApiToS3Operator
8  | from airflow.operators.redshift_to_s3_operator import RedshiftToS3Operator
9  | from airflow.operators.s3_file_transform_operator import S3FileTransformOperator
10 | from airflow.operators.s3_to_redshift_operator import S3ToRedshiftOperator
11 | from airflow.sensors.s3_key_sensor import S3KeySensor
12 + from airflow.providers.amazon.aws.transfers.google_api_to_s3 import GoogleApiToS3Operator
13 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.redshift_to_s3_operator.RedshiftToS3Operator` is moved into `amazon` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:24:1
   |
24 | RedshiftToS3Operator()
   | ^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-amazon>=1.0.0` and use `RedshiftToS3Operator` from `airflow.providers.amazon.aws.transfers.redshift_to_s3` instead.
   |
8  | from airflow.operators.google_api_to_s3_transfer import GoogleApiToS3Operator
   - from airflow.operators.redshift_to_s3_operator import RedshiftToS3Operator
9  | from airflow.operators.s3_file_transform_operator import S3FileTransformOperator
10 | from airflow.operators.s3_to_redshift_operator import S3ToRedshiftOperator
11 | from airflow.sensors.s3_key_sensor import S3KeySensor
12 + from airflow.providers.amazon.aws.transfers.redshift_to_s3 import RedshiftToS3Operator
13 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.s3_file_transform_operator.S3FileTransformOperator` is moved into `amazon` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:26:1
   |
26 | S3FileTransformOperator()
   | ^^^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-amazon>=3.0.0` and use `S3FileTransformOperator` from `airflow.providers.amazon.aws.operators.s3` instead.
   |
9  | from airflow.operators.redshift_to_s3_operator import RedshiftToS3Operator
   - from airflow.operators.s3_file_transform_operator import S3FileTransformOperator
10 | from airflow.operators.s3_to_redshift_operator import S3ToRedshiftOperator
11 | from airflow.sensors.s3_key_sensor import S3KeySensor
12 + from airflow.providers.amazon.aws.operators.s3 import S3FileTransformOperator
13 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.s3_to_redshift_operator.S3ToRedshiftOperator` is moved into `amazon` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:28:1
   |
28 | S3ToRedshiftOperator()
   | ^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-amazon>=1.0.0` and use `S3ToRedshiftOperator` from `airflow.providers.amazon.aws.transfers.s3_to_redshift` instead.
   |
10 | from airflow.operators.s3_file_transform_operator import S3FileTransformOperator
   - from airflow.operators.s3_to_redshift_operator import S3ToRedshiftOperator
11 | from airflow.sensors.s3_key_sensor import S3KeySensor
12 + from airflow.providers.amazon.aws.transfers.s3_to_redshift import S3ToRedshiftOperator
13 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.sensors.s3_key_sensor.S3KeySensor` is moved into `amazon` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:30:1
   |
30 | S3KeySensor()
   | ^^^^^^^^^^^
help: Install `apache-airflow-providers-amazon>=1.0.0` and use `S3KeySensor` from `airflow.providers.amazon.aws.sensors.s3` instead.
   |
11 | from airflow.operators.s3_to_redshift_operator import S3ToRedshiftOperator
   - from airflow.sensors.s3_key_sensor import S3KeySensor
12 + from airflow.providers.amazon.aws.sensors.s3 import S3KeySensor
13 |
   |
note: This is an unsafe fix and may change runtime behavior
```

Historical transfer class names are mapped individually as well.

```py
from airflow.operators.google_api_to_s3_transfer import GoogleApiToS3Transfer

# snapshot: airflow3-moved-to-provider
GoogleApiToS3Transfer()

from airflow.operators.redshift_to_s3_operator import RedshiftToS3Transfer

# snapshot: airflow3-moved-to-provider
RedshiftToS3Transfer()

from airflow.operators.s3_to_redshift_operator import S3ToRedshiftTransfer

# snapshot: airflow3-moved-to-provider
S3ToRedshiftTransfer()

```

```snapshot
error[AIR302]: `airflow.operators.google_api_to_s3_transfer.GoogleApiToS3Transfer` is moved into `amazon` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:35:1
   |
35 | GoogleApiToS3Transfer()
   | ^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-amazon>=1.0.0` and use `GoogleApiToS3Operator` from `airflow.providers.amazon.aws.transfers.google_api_to_s3` instead.
   |
32 | from airflow.operators.google_api_to_s3_transfer import GoogleApiToS3Transfer
33 + from airflow.providers.amazon.aws.transfers.google_api_to_s3 import GoogleApiToS3Operator
34 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.redshift_to_s3_operator.RedshiftToS3Transfer` is moved into `amazon` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:40:1
   |
40 | RedshiftToS3Transfer()
   | ^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-amazon>=1.0.0` and use `RedshiftToS3Operator` from `airflow.providers.amazon.aws.transfers.redshift_to_s3` instead.
   |
37 | from airflow.operators.redshift_to_s3_operator import RedshiftToS3Transfer
38 + from airflow.providers.amazon.aws.transfers.redshift_to_s3 import RedshiftToS3Operator
39 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.s3_to_redshift_operator.S3ToRedshiftTransfer` is moved into `amazon` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:45:1
   |
45 | S3ToRedshiftTransfer()
   | ^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-amazon>=1.0.0` and use `S3ToRedshiftOperator` from `airflow.providers.amazon.aws.transfers.s3_to_redshift` instead.
   |
42 | from airflow.operators.s3_to_redshift_operator import S3ToRedshiftTransfer
43 + from airflow.providers.amazon.aws.transfers.s3_to_redshift import S3ToRedshiftOperator
44 |
   |
note: This is an unsafe fix and may change runtime behavior
```

## Celery

Celery’s default configuration, application, and executor moved to the Celery provider.

```py
from __future__ import annotations

from airflow.config_templates.default_celery import DEFAULT_CELERY_CONFIG
from airflow.executors.celery_executor import (
    CeleryExecutor,
    app,
)

# snapshot: airflow3-moved-to-provider
DEFAULT_CELERY_CONFIG

# snapshot: airflow3-moved-to-provider
app
# snapshot: airflow3-moved-to-provider
CeleryExecutor()

```

```snapshot
error[AIR302]: `airflow.config_templates.default_celery.DEFAULT_CELERY_CONFIG` is moved into `celery` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:10:1
   |
10 | DEFAULT_CELERY_CONFIG
   | ^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-celery>=3.3.0` and use `DEFAULT_CELERY_CONFIG` from `airflow.providers.celery.executors.default_celery` instead.
  |
2 |
  - from airflow.config_templates.default_celery import DEFAULT_CELERY_CONFIG
3 | from airflow.executors.celery_executor import (
4 |     CeleryExecutor,
5 |     app,
6 | )
7 + from airflow.providers.celery.executors.default_celery import DEFAULT_CELERY_CONFIG
8 |
  |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.executors.celery_executor.app` is moved into `celery` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:13:1
   |
13 | app
   | ^^^
help: Install `apache-airflow-providers-celery>=3.3.0` and use `app` from `airflow.providers.celery.executors.celery_executor_utils` instead.
  |
5 |     CeleryExecutor,
  -     app,
6 | )
7 + from airflow.providers.celery.executors.celery_executor_utils import app
8 |
  |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.executors.celery_executor.CeleryExecutor` is moved into `celery` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:15:1
   |
15 | CeleryExecutor()
   | ^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-celery>=3.3.0` and use `CeleryExecutor` from `airflow.providers.celery.executors.celery_executor` instead.
  |
4 | from airflow.executors.celery_executor import (
  -     CeleryExecutor,
5 |     app,
6 | )
7 + from airflow.providers.celery.executors.celery_executor import CeleryExecutor
8 |
  |
note: This is an unsafe fix and may change runtime behavior
```

## Common SQL

Database API hooks and protocols moved to the common SQL provider.

```py
from __future__ import annotations

from airflow.hooks.dbapi import (
    ConnectorProtocol,
    DbApiHook,
)

# snapshot: airflow3-moved-to-provider
ConnectorProtocol()
# snapshot: airflow3-moved-to-provider
DbApiHook()

```

```snapshot
error[AIR302]: `airflow.hooks.dbapi.ConnectorProtocol` is moved into `common-sql` provider in Airflow 3.0;
 --> src/mdtest_snippet.py:9:1
  |
9 | ConnectorProtocol()
  | ^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-common-sql>=1.0.0` and use `ConnectorProtocol` from `airflow.providers.common.sql.hooks.sql` instead.
  |
3 | from airflow.hooks.dbapi import (
  -     ConnectorProtocol,
4 |     DbApiHook,
5 | )
6 + from airflow.providers.common.sql.hooks.sql import ConnectorProtocol
7 |
  |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.hooks.dbapi.DbApiHook` is moved into `common-sql` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:11:1
   |
11 | DbApiHook()
   | ^^^^^^^^^
help: Install `apache-airflow-providers-common-sql>=1.0.0` and use `DbApiHook` from `airflow.providers.common.sql.hooks.sql` instead.
  |
4 |     ConnectorProtocol,
  -     DbApiHook,
5 | )
6 + from airflow.providers.common.sql.hooks.sql import DbApiHook
7 |
  |
note: This is an unsafe fix and may change runtime behavior
```

SQL check operators are mapped from their original modules, including older aliases.

```py
from airflow.hooks.dbapi_hook import DbApiHook
from airflow.operators.check_operator import SQLCheckOperator

# snapshot: airflow3-moved-to-provider
DbApiHook()
# snapshot: airflow3-moved-to-provider
SQLCheckOperator()


from airflow.operators.check_operator import CheckOperator
from airflow.operators.sql import SQLCheckOperator

# snapshot: airflow3-moved-to-provider
SQLCheckOperator()
# snapshot: airflow3-moved-to-provider
CheckOperator()


from airflow.operators.druid_check_operator import CheckOperator

# snapshot: airflow3-moved-to-provider
CheckOperator()


from airflow.operators.presto_check_operator import CheckOperator

# snapshot: airflow3-moved-to-provider
CheckOperator()


```

```snapshot
error[AIR302]: `airflow.hooks.dbapi_hook.DbApiHook` is moved into `common-sql` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:17:1
   |
17 | DbApiHook()
   | ^^^^^^^^^
help: Install `apache-airflow-providers-common-sql>=1.0.0` and use `DbApiHook` from `airflow.providers.common.sql.hooks.sql` instead.
   |
12 |
   - from airflow.hooks.dbapi_hook import DbApiHook
13 | from airflow.operators.check_operator import SQLCheckOperator
14 + from airflow.providers.common.sql.hooks.sql import DbApiHook
15 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.check_operator.SQLCheckOperator` is moved into `common-sql` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:19:1
   |
19 | SQLCheckOperator()
   | ^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-common-sql>=1.1.0` and use `SQLCheckOperator` from `airflow.providers.common.sql.operators.sql` instead.
   |
13 | from airflow.hooks.dbapi_hook import DbApiHook
   - from airflow.operators.check_operator import SQLCheckOperator
14 + from airflow.providers.common.sql.operators.sql import SQLCheckOperator
15 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.sql.SQLCheckOperator` is moved into `common-sql` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:26:1
   |
26 | SQLCheckOperator()
   | ^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-common-sql>=1.1.0` and use `SQLCheckOperator` from `airflow.providers.common.sql.operators.sql` instead.
   |
22 | from airflow.operators.check_operator import CheckOperator
   - from airflow.operators.sql import SQLCheckOperator
23 + from airflow.providers.common.sql.operators.sql import SQLCheckOperator
24 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.check_operator.CheckOperator` is moved into `common-sql` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:28:1
   |
28 | CheckOperator()
   | ^^^^^^^^^^^^^
help: Install `apache-airflow-providers-common-sql>=1.1.0` and use `SQLCheckOperator` from `airflow.providers.common.sql.operators.sql` instead.
   |
23 | from airflow.operators.sql import SQLCheckOperator
24 + from airflow.providers.common.sql.operators.sql import SQLCheckOperator
25 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.druid_check_operator.CheckOperator` is moved into `common-sql` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:34:1
   |
34 | CheckOperator()
   | ^^^^^^^^^^^^^
help: Install `apache-airflow-providers-common-sql>=1.1.0` and use `SQLCheckOperator` from `airflow.providers.common.sql.operators.sql` instead.
   |
31 | from airflow.operators.druid_check_operator import CheckOperator
32 + from airflow.providers.common.sql.operators.sql import SQLCheckOperator
33 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.presto_check_operator.CheckOperator` is moved into `common-sql` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:40:1
   |
40 | CheckOperator()
   | ^^^^^^^^^^^^^
help: Install `apache-airflow-providers-common-sql>=1.1.0` and use `SQLCheckOperator` from `airflow.providers.common.sql.operators.sql` instead.
   |
37 | from airflow.operators.presto_check_operator import CheckOperator
38 + from airflow.providers.common.sql.operators.sql import SQLCheckOperator
39 |
   |
note: This is an unsafe fix and may change runtime behavior
```

Interval-check operators have distinct replacements for their original import paths.

```py
from airflow.operators.check_operator import (
    IntervalCheckOperator,
    SQLIntervalCheckOperator,
)
from airflow.operators.druid_check_operator import DruidCheckOperator
from airflow.operators.presto_check_operator import PrestoCheckOperator

# snapshot: airflow3-moved-to-provider
DruidCheckOperator()
# snapshot: airflow3-moved-to-provider
PrestoCheckOperator()
# snapshot: airflow3-moved-to-provider
IntervalCheckOperator()
# snapshot: airflow3-moved-to-provider
SQLIntervalCheckOperator()


from airflow.operators.presto_check_operator import (
    IntervalCheckOperator,
    PrestoIntervalCheckOperator,
)
from airflow.operators.sql import SQLIntervalCheckOperator

# snapshot: airflow3-moved-to-provider
IntervalCheckOperator()
# snapshot: airflow3-moved-to-provider
SQLIntervalCheckOperator()
# snapshot: airflow3-moved-to-provider
PrestoIntervalCheckOperator()


```

```snapshot
error[AIR302]: `airflow.operators.druid_check_operator.DruidCheckOperator` is moved into `common-sql` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:51:1
   |
51 | DruidCheckOperator()
   | ^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-common-sql>=1.1.0` and use `SQLCheckOperator` from `airflow.providers.common.sql.operators.sql` instead.
   |
48 | from airflow.operators.presto_check_operator import PrestoCheckOperator
49 + from airflow.providers.common.sql.operators.sql import SQLCheckOperator
50 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.presto_check_operator.PrestoCheckOperator` is moved into `common-sql` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:53:1
   |
53 | PrestoCheckOperator()
   | ^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-common-sql>=1.1.0` and use `SQLCheckOperator` from `airflow.providers.common.sql.operators.sql` instead.
   |
48 | from airflow.operators.presto_check_operator import PrestoCheckOperator
49 + from airflow.providers.common.sql.operators.sql import SQLCheckOperator
50 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.check_operator.IntervalCheckOperator` is moved into `common-sql` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:55:1
   |
55 | IntervalCheckOperator()
   | ^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-common-sql>=1.1.0` and use `SQLIntervalCheckOperator` from `airflow.providers.common.sql.operators.sql` instead.
   |
44 |     IntervalCheckOperator,
   -     SQLIntervalCheckOperator,
45 | )
46 | from airflow.operators.druid_check_operator import DruidCheckOperator
47 | from airflow.operators.presto_check_operator import PrestoCheckOperator
48 + from airflow.providers.common.sql.operators.sql import SQLIntervalCheckOperator
49 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.check_operator.SQLIntervalCheckOperator` is moved into `common-sql` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:57:1
   |
57 | SQLIntervalCheckOperator()
   | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-common-sql>=1.1.0` and use `SQLIntervalCheckOperator` from `airflow.providers.common.sql.operators.sql` instead.
   |
44 |     IntervalCheckOperator,
   -     SQLIntervalCheckOperator,
45 | )
46 | from airflow.operators.druid_check_operator import DruidCheckOperator
47 | from airflow.operators.presto_check_operator import PrestoCheckOperator
48 + from airflow.providers.common.sql.operators.sql import SQLIntervalCheckOperator
49 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.presto_check_operator.IntervalCheckOperator` is moved into `common-sql` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:67:1
   |
67 | IntervalCheckOperator()
   | ^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-common-sql>=1.1.0` and use `SQLIntervalCheckOperator` from `airflow.providers.common.sql.operators.sql` instead.
   |
64 | from airflow.operators.sql import SQLIntervalCheckOperator
65 + from airflow.providers.common.sql.operators.sql import SQLIntervalCheckOperator
66 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.sql.SQLIntervalCheckOperator` is moved into `common-sql` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:69:1
   |
69 | SQLIntervalCheckOperator()
   | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-common-sql>=1.1.0` and use `SQLIntervalCheckOperator` from `airflow.providers.common.sql.operators.sql` instead.
   |
63 | )
   - from airflow.operators.sql import SQLIntervalCheckOperator
64 + from airflow.providers.common.sql.operators.sql import SQLIntervalCheckOperator
65 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.presto_check_operator.PrestoIntervalCheckOperator` is moved into `common-sql` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:71:1
   |
71 | PrestoIntervalCheckOperator()
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-common-sql>=1.1.0` and use `SQLIntervalCheckOperator` from `airflow.providers.common.sql.operators.sql` instead.
   |
64 | from airflow.operators.sql import SQLIntervalCheckOperator
65 + from airflow.providers.common.sql.operators.sql import SQLIntervalCheckOperator
66 |
   |
note: This is an unsafe fix and may change runtime behavior
```

Threshold-check operator aliases also map to the provider.

```py
from airflow.operators.check_operator import (
    SQLThresholdCheckOperator,
    ThresholdCheckOperator,
)

# snapshot: airflow3-moved-to-provider
SQLThresholdCheckOperator()
# snapshot: airflow3-moved-to-provider
ThresholdCheckOperator()


from airflow.operators.sql import SQLThresholdCheckOperator

# snapshot: airflow3-moved-to-provider
SQLThresholdCheckOperator()


```

```snapshot
error[AIR302]: `airflow.operators.check_operator.SQLThresholdCheckOperator` is moved into `common-sql` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:80:1
   |
80 | SQLThresholdCheckOperator()
   | ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-common-sql>=1.1.0` and use `SQLThresholdCheckOperator` from `airflow.providers.common.sql.operators.sql` instead.
   |
74 | from airflow.operators.check_operator import (
   -     SQLThresholdCheckOperator,
75 |     ThresholdCheckOperator,
76 | )
77 + from airflow.providers.common.sql.operators.sql import SQLThresholdCheckOperator
78 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.check_operator.ThresholdCheckOperator` is moved into `common-sql` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:82:1
   |
82 | ThresholdCheckOperator()
   | ^^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-common-sql>=1.1.0` and use `SQLThresholdCheckOperator` from `airflow.providers.common.sql.operators.sql` instead.
   |
74 | from airflow.operators.check_operator import (
   -     SQLThresholdCheckOperator,
75 |     ThresholdCheckOperator,
76 | )
77 + from airflow.providers.common.sql.operators.sql import SQLThresholdCheckOperator
78 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.sql.SQLThresholdCheckOperator` is moved into `common-sql` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:88:1
   |
88 | SQLThresholdCheckOperator()
   | ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-common-sql>=1.1.0` and use `SQLThresholdCheckOperator` from `airflow.providers.common.sql.operators.sql` instead.
   |
84 |
   - from airflow.operators.sql import SQLThresholdCheckOperator
85 + from airflow.providers.common.sql.operators.sql import SQLThresholdCheckOperator
86 |
   |
note: This is an unsafe fix and may change runtime behavior
```

Value-check operators are mapped from the check, Presto, and SQL modules.

```py
from airflow.operators.check_operator import (
    SQLValueCheckOperator,
    ValueCheckOperator,
)

# snapshot: airflow3-moved-to-provider
SQLValueCheckOperator()
# snapshot: airflow3-moved-to-provider
ValueCheckOperator()


from airflow.operators.presto_check_operator import (
    PrestoValueCheckOperator,
    ValueCheckOperator,
)
from airflow.operators.sql import SQLValueCheckOperator

# snapshot: airflow3-moved-to-provider
SQLValueCheckOperator()
# snapshot: airflow3-moved-to-provider
ValueCheckOperator()
# snapshot: airflow3-moved-to-provider
PrestoValueCheckOperator()


```

```snapshot
error[AIR302]: `airflow.operators.check_operator.SQLValueCheckOperator` is moved into `common-sql` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:97:1
   |
97 | SQLValueCheckOperator()
   | ^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-common-sql>=1.1.0` and use `SQLValueCheckOperator` from `airflow.providers.common.sql.operators.sql` instead.
   |
91 | from airflow.operators.check_operator import (
   -     SQLValueCheckOperator,
92 |     ValueCheckOperator,
93 | )
94 + from airflow.providers.common.sql.operators.sql import SQLValueCheckOperator
95 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.check_operator.ValueCheckOperator` is moved into `common-sql` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:99:1
   |
99 | ValueCheckOperator()
   | ^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-common-sql>=1.1.0` and use `SQLValueCheckOperator` from `airflow.providers.common.sql.operators.sql` instead.
   |
91 | from airflow.operators.check_operator import (
   -     SQLValueCheckOperator,
92 |     ValueCheckOperator,
93 | )
94 + from airflow.providers.common.sql.operators.sql import SQLValueCheckOperator
95 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.sql.SQLValueCheckOperator` is moved into `common-sql` provider in Airflow 3.0;
   --> src/mdtest_snippet.py:109:1
    |
109 | SQLValueCheckOperator()
    | ^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-common-sql>=1.1.0` and use `SQLValueCheckOperator` from `airflow.providers.common.sql.operators.sql` instead.
    |
105 | )
    - from airflow.operators.sql import SQLValueCheckOperator
106 + from airflow.providers.common.sql.operators.sql import SQLValueCheckOperator
107 |
    |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.presto_check_operator.ValueCheckOperator` is moved into `common-sql` provider in Airflow 3.0;
   --> src/mdtest_snippet.py:111:1
    |
111 | ValueCheckOperator()
    | ^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-common-sql>=1.1.0` and use `SQLValueCheckOperator` from `airflow.providers.common.sql.operators.sql` instead.
    |
106 | from airflow.operators.sql import SQLValueCheckOperator
107 + from airflow.providers.common.sql.operators.sql import SQLValueCheckOperator
108 |
    |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.presto_check_operator.PrestoValueCheckOperator` is moved into `common-sql` provider in Airflow 3.0;
   --> src/mdtest_snippet.py:113:1
    |
113 | PrestoValueCheckOperator()
    | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-common-sql>=1.1.0` and use `SQLValueCheckOperator` from `airflow.providers.common.sql.operators.sql` instead.
    |
106 | from airflow.operators.sql import SQLValueCheckOperator
107 + from airflow.providers.common.sql.operators.sql import SQLValueCheckOperator
108 |
    |
note: This is an unsafe fix and may change runtime behavior
```

The base, branching, table, and column operators and SQL parsing helpers moved too.

```py
from airflow.operators.sql import (
    BaseSQLOperator,
    BranchSQLOperator,
    SQLColumnCheckOperator,
    SQLTableCheckOperator,
    _convert_to_float_if_possible,
    parse_boolean,
)

# snapshot: airflow3-moved-to-provider
BaseSQLOperator()
# snapshot: airflow3-moved-to-provider
BranchSQLOperator()
# snapshot: airflow3-moved-to-provider
SQLTableCheckOperator()
# snapshot: airflow3-moved-to-provider
SQLColumnCheckOperator()
# snapshot: airflow3-moved-to-provider
_convert_to_float_if_possible()
# snapshot: airflow3-moved-to-provider
parse_boolean()


```

```snapshot
error[AIR302]: `airflow.operators.sql.BaseSQLOperator` is moved into `common-sql` provider in Airflow 3.0;
   --> src/mdtest_snippet.py:126:1
    |
126 | BaseSQLOperator()
    | ^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-common-sql>=1.1.0` and use `BaseSQLOperator` from `airflow.providers.common.sql.operators.sql` instead.
    |
116 | from airflow.operators.sql import (
    -     BaseSQLOperator,
117 |     BranchSQLOperator,
--------------------------------------------------------------------------------
122 | )
123 + from airflow.providers.common.sql.operators.sql import BaseSQLOperator
124 |
    |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.sql.BranchSQLOperator` is moved into `common-sql` provider in Airflow 3.0;
   --> src/mdtest_snippet.py:128:1
    |
128 | BranchSQLOperator()
    | ^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-common-sql>=1.1.0` and use `BranchSQLOperator` from `airflow.providers.common.sql.operators.sql` instead.
    |
117 |     BaseSQLOperator,
    -     BranchSQLOperator,
118 |     SQLColumnCheckOperator,
--------------------------------------------------------------------------------
122 | )
123 + from airflow.providers.common.sql.operators.sql import BranchSQLOperator
124 |
    |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.sql.SQLTableCheckOperator` is moved into `common-sql` provider in Airflow 3.0;
   --> src/mdtest_snippet.py:130:1
    |
130 | SQLTableCheckOperator()
    | ^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-common-sql>=1.1.0` and use `SQLTableCheckOperator` from `airflow.providers.common.sql.operators.sql` instead.
    |
119 |     SQLColumnCheckOperator,
    -     SQLTableCheckOperator,
120 |     _convert_to_float_if_possible,
121 |     parse_boolean,
122 | )
123 + from airflow.providers.common.sql.operators.sql import SQLTableCheckOperator
124 |
    |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.sql.SQLColumnCheckOperator` is moved into `common-sql` provider in Airflow 3.0;
   --> src/mdtest_snippet.py:132:1
    |
132 | SQLColumnCheckOperator()
    | ^^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-common-sql>=1.0.0` and use `SQLColumnCheckOperator` from `airflow.providers.common.sql.operators.sql` instead.
    |
118 |     BranchSQLOperator,
    -     SQLColumnCheckOperator,
119 |     SQLTableCheckOperator,
120 |     _convert_to_float_if_possible,
121 |     parse_boolean,
122 | )
123 + from airflow.providers.common.sql.operators.sql import SQLColumnCheckOperator
124 |
    |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.sql._convert_to_float_if_possible` is moved into `common-sql` provider in Airflow 3.0;
   --> src/mdtest_snippet.py:134:1
    |
134 | _convert_to_float_if_possible()
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-common-sql>=1.0.0` and use `_convert_to_float_if_possible` from `airflow.providers.common.sql.operators.sql` instead.
    |
120 |     SQLTableCheckOperator,
    -     _convert_to_float_if_possible,
121 |     parse_boolean,
122 | )
123 + from airflow.providers.common.sql.operators.sql import _convert_to_float_if_possible
124 |
    |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.sql.parse_boolean` is moved into `common-sql` provider in Airflow 3.0;
   --> src/mdtest_snippet.py:136:1
    |
136 | parse_boolean()
    | ^^^^^^^^^^^^^
help: Install `apache-airflow-providers-common-sql>=1.0.0` and use `parse_boolean` from `airflow.providers.common.sql.operators.sql` instead.
    |
121 |     _convert_to_float_if_possible,
    -     parse_boolean,
122 | )
123 + from airflow.providers.common.sql.operators.sql import parse_boolean
124 |
    |
note: This is an unsafe fix and may change runtime behavior
```

Both historical SQL sensor imports are reported.

```py
from airflow.sensors.sql import SqlSensor

# snapshot: airflow3-moved-to-provider
SqlSensor()


from airflow.sensors.sql_sensor import SqlSensor

# snapshot: airflow3-moved-to-provider
SqlSensor()


```

```snapshot
error[AIR302]: `airflow.sensors.sql.SqlSensor` is moved into `common-sql` provider in Airflow 3.0;
   --> src/mdtest_snippet.py:142:1
    |
142 | SqlSensor()
    | ^^^^^^^^^
help: Install `apache-airflow-providers-common-sql>=1.0.0` and use `SqlSensor` from `airflow.providers.common.sql.sensors.sql` instead.
    |
138 |
    - from airflow.sensors.sql import SqlSensor
139 + from airflow.providers.common.sql.sensors.sql import SqlSensor
140 |
    |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.sensors.sql_sensor.SqlSensor` is moved into `common-sql` provider in Airflow 3.0;
   --> src/mdtest_snippet.py:148:1
    |
148 | SqlSensor()
    | ^^^^^^^^^
help: Install `apache-airflow-providers-common-sql>=1.0.0` and use `SqlSensor` from `airflow.providers.common.sql.sensors.sql` instead.
    |
144 |
    - from airflow.sensors.sql_sensor import SqlSensor
145 + from airflow.providers.common.sql.sensors.sql import SqlSensor
146 |
    |
note: This is an unsafe fix and may change runtime behavior
```

Names already imported from the provider are accepted.

```py
from airflow.providers.common.sql.operators.sql import SQLExecuteQueryOperator

SQLExecuteQueryOperator()
SQLExecuteQueryOperator()
SQLExecuteQueryOperator()
SQLExecuteQueryOperator()
SQLExecuteQueryOperator()
SQLExecuteQueryOperator()

```

## Dask executor

The Dask executor moved to its provider.

```py
from __future__ import annotations

from airflow.executors.dask_executor import DaskExecutor

# snapshot: airflow3-moved-to-provider
DaskExecutor()

```

```snapshot
error[AIR302]: `airflow.executors.dask_executor.DaskExecutor` is moved into `daskexecutor` provider in Airflow 3.0;
 --> src/mdtest_snippet.py:6:1
  |
6 | DaskExecutor()
  | ^^^^^^^^^^^^
help: Install `apache-airflow-providers-daskexecutor>=1.0.0` and use `DaskExecutor` from `airflow.providers.daskexecutor.executors.dask_executor` instead.
  |
2 |
  - from airflow.executors.dask_executor import DaskExecutor
3 + from airflow.providers.daskexecutor.executors.dask_executor import DaskExecutor
4 |
  |
note: This is an unsafe fix and may change runtime behavior
```

## Druid

Druid hooks and Hive-to-Druid operators moved to the Druid provider.

```py
from __future__ import annotations

from airflow.hooks.druid_hook import (
    DruidDbApiHook,
    DruidHook,
)
from airflow.operators.hive_to_druid import (
    HiveToDruidOperator,
    HiveToDruidTransfer,
)

# snapshot: airflow3-moved-to-provider
DruidDbApiHook()
# snapshot: airflow3-moved-to-provider
DruidHook()

# snapshot: airflow3-moved-to-provider
HiveToDruidOperator()
# snapshot: airflow3-moved-to-provider
HiveToDruidTransfer()

```

```snapshot
error[AIR302]: `airflow.hooks.druid_hook.DruidDbApiHook` is moved into `apache-druid` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:13:1
   |
13 | DruidDbApiHook()
   | ^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-apache-druid>=1.0.0` and use `DruidDbApiHook` from `airflow.providers.apache.druid.hooks.druid` instead.
   |
3  | from airflow.hooks.druid_hook import (
   -     DruidDbApiHook,
4  |     DruidHook,
--------------------------------------------------------------------------------
9  | )
10 + from airflow.providers.apache.druid.hooks.druid import DruidDbApiHook
11 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.hooks.druid_hook.DruidHook` is moved into `apache-druid` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:15:1
   |
15 | DruidHook()
   | ^^^^^^^^^
help: Install `apache-airflow-providers-apache-druid>=1.0.0` and use `DruidHook` from `airflow.providers.apache.druid.hooks.druid` instead.
   |
4  |     DruidDbApiHook,
   -     DruidHook,
5  | )
--------------------------------------------------------------------------------
9  | )
10 + from airflow.providers.apache.druid.hooks.druid import DruidHook
11 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.hive_to_druid.HiveToDruidOperator` is moved into `apache-druid` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:18:1
   |
18 | HiveToDruidOperator()
   | ^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-apache-druid>=1.0.0` and use `HiveToDruidOperator` from `airflow.providers.apache.druid.transfers.hive_to_druid` instead.
   |
7  | from airflow.operators.hive_to_druid import (
   -     HiveToDruidOperator,
8  |     HiveToDruidTransfer,
9  | )
10 + from airflow.providers.apache.druid.transfers.hive_to_druid import HiveToDruidOperator
11 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.hive_to_druid.HiveToDruidTransfer` is moved into `apache-druid` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:20:1
   |
20 | HiveToDruidTransfer()
   | ^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-apache-druid>=1.0.0` and use `HiveToDruidOperator` from `airflow.providers.apache.druid.transfers.hive_to_druid` instead.
   |
7  | from airflow.operators.hive_to_druid import (
   -     HiveToDruidOperator,
8  |     HiveToDruidTransfer,
9  | )
10 + from airflow.providers.apache.druid.transfers.hive_to_druid import HiveToDruidOperator
11 |
   |
note: This is an unsafe fix and may change runtime behavior
```

## Flask AppBuilder

Basic authentication backend names moved to the FAB provider.

```py
from __future__ import annotations

from airflow.api.auth.backend.basic_auth import (
    CLIENT_AUTH,
    auth_current_user,
    init_app,
    requires_authentication,
)

# snapshot: airflow3-moved-to-provider
CLIENT_AUTH
# snapshot: airflow3-moved-to-provider
init_app()
# snapshot: airflow3-moved-to-provider
auth_current_user()
# snapshot: airflow3-moved-to-provider
requires_authentication()

```

```snapshot
error[AIR302]: `airflow.api.auth.backend.basic_auth.CLIENT_AUTH` is moved into `fab` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:11:1
   |
11 | CLIENT_AUTH
   | ^^^^^^^^^^^
help: Install `apache-airflow-providers-fab>=1.0.0` and use `CLIENT_AUTH` from `airflow.providers.fab.auth_manager.api.auth.backend.basic_auth` instead.
  |
3 | from airflow.api.auth.backend.basic_auth import (
  -     CLIENT_AUTH,
4 |     auth_current_user,
5 |     init_app,
6 |     requires_authentication,
7 | )
8 + from airflow.providers.fab.auth_manager.api.auth.backend.basic_auth import CLIENT_AUTH
9 |
  |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.api.auth.backend.basic_auth.init_app` is moved into `fab` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:13:1
   |
13 | init_app()
   | ^^^^^^^^
help: Install `apache-airflow-providers-fab>=1.0.0` and use `init_app` from `airflow.providers.fab.auth_manager.api.auth.backend.basic_auth` instead.
  |
5 |     auth_current_user,
  -     init_app,
6 |     requires_authentication,
7 | )
8 + from airflow.providers.fab.auth_manager.api.auth.backend.basic_auth import init_app
9 |
  |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.api.auth.backend.basic_auth.auth_current_user` is moved into `fab` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:15:1
   |
15 | auth_current_user()
   | ^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-fab>=1.0.0` and use `auth_current_user` from `airflow.providers.fab.auth_manager.api.auth.backend.basic_auth` instead.
  |
4 |     CLIENT_AUTH,
  -     auth_current_user,
5 |     init_app,
6 |     requires_authentication,
7 | )
8 + from airflow.providers.fab.auth_manager.api.auth.backend.basic_auth import auth_current_user
9 |
  |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.api.auth.backend.basic_auth.requires_authentication` is moved into `fab` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:17:1
   |
17 | requires_authentication()
   | ^^^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-fab>=1.0.0` and use `requires_authentication` from `airflow.providers.fab.auth_manager.api.auth.backend.basic_auth` instead.
  |
6 |     init_app,
  -     requires_authentication,
7 | )
8 + from airflow.providers.fab.auth_manager.api.auth.backend.basic_auth import requires_authentication
9 |
  |
note: This is an unsafe fix and may change runtime behavior
```

Kerberos backend names are mapped from the original API backend.

```py
from airflow.api.auth.backend.kerberos_auth import (
    CLIENT_AUTH,
    find_user,
    init_app,
    log,
    requires_authentication,
)

# snapshot: airflow3-moved-to-provider
log()
# snapshot: airflow3-moved-to-provider
CLIENT_AUTH
# snapshot: airflow3-moved-to-provider
find_user()
# snapshot: airflow3-moved-to-provider
init_app()
# snapshot: airflow3-moved-to-provider
requires_authentication()

```

```snapshot
error[AIR302]: `airflow.api.auth.backend.kerberos_auth.log` is moved into `fab` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:28:1
   |
28 | log()
   | ^^^
help: Install `apache-airflow-providers-fab>=1.0.0` and use `log` from `airflow.providers.fab.auth_manager.api.auth.backend.kerberos_auth` instead.
   |
22 |     init_app,
   -     log,
23 |     requires_authentication,
24 | )
25 + from airflow.providers.fab.auth_manager.api.auth.backend.kerberos_auth import log
26 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.api.auth.backend.kerberos_auth.CLIENT_AUTH` is moved into `fab` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:30:1
   |
30 | CLIENT_AUTH
   | ^^^^^^^^^^^
help: Install `apache-airflow-providers-fab>=1.0.0` and use `CLIENT_AUTH` from `airflow.providers.fab.auth_manager.api.auth.backend.kerberos_auth` instead.
   |
19 | from airflow.api.auth.backend.kerberos_auth import (
   -     CLIENT_AUTH,
20 |     find_user,
--------------------------------------------------------------------------------
24 | )
25 + from airflow.providers.fab.auth_manager.api.auth.backend.kerberos_auth import CLIENT_AUTH
26 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.api.auth.backend.kerberos_auth.find_user` is moved into `fab` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:32:1
   |
32 | find_user()
   | ^^^^^^^^^
help: Install `apache-airflow-providers-fab>=1.0.0` and use `find_user` from `airflow.providers.fab.auth_manager.api.auth.backend.kerberos_auth` instead.
   |
20 |     CLIENT_AUTH,
   -     find_user,
21 |     init_app,
22 |     log,
23 |     requires_authentication,
24 | )
25 + from airflow.providers.fab.auth_manager.api.auth.backend.kerberos_auth import find_user
26 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.api.auth.backend.kerberos_auth.init_app` is moved into `fab` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:34:1
   |
34 | init_app()
   | ^^^^^^^^
help: Install `apache-airflow-providers-fab>=1.0.0` and use `init_app` from `airflow.providers.fab.auth_manager.api.auth.backend.kerberos_auth` instead.
   |
21 |     find_user,
   -     init_app,
22 |     log,
23 |     requires_authentication,
24 | )
25 + from airflow.providers.fab.auth_manager.api.auth.backend.kerberos_auth import init_app
26 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.api.auth.backend.kerberos_auth.requires_authentication` is moved into `fab` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:36:1
   |
36 | requires_authentication()
   | ^^^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-fab>=1.0.0` and use `requires_authentication` from `airflow.providers.fab.auth_manager.api.auth.backend.kerberos_auth` instead.
   |
23 |     log,
   -     requires_authentication,
24 | )
25 + from airflow.providers.fab.auth_manager.api.auth.backend.kerberos_auth import requires_authentication
26 |
   |
note: This is an unsafe fix and may change runtime behavior
```

The previous FAB auth-manager backend path is mapped separately.

```py
from airflow.auth.managers.fab.api.auth.backend.kerberos_auth import (
    CLIENT_AUTH,
    find_user,
    init_app,
    log,
    requires_authentication,
)

# snapshot: airflow3-moved-to-provider
log()
# snapshot: airflow3-moved-to-provider
CLIENT_AUTH
# snapshot: airflow3-moved-to-provider
find_user()
# snapshot: airflow3-moved-to-provider
init_app()
# snapshot: airflow3-moved-to-provider
requires_authentication()

```

```snapshot
error[AIR302]: `airflow.auth.managers.fab.api.auth.backend.kerberos_auth.log` is moved into `fab` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:47:1
   |
47 | log()
   | ^^^
help: Install `apache-airflow-providers-fab>=1.0.0` and use `log` from `airflow.providers.fab.auth_manager.api.auth.backend.kerberos_auth` instead.
   |
41 |     init_app,
   -     log,
42 |     requires_authentication,
43 | )
44 + from airflow.providers.fab.auth_manager.api.auth.backend.kerberos_auth import log
45 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.auth.managers.fab.api.auth.backend.kerberos_auth.CLIENT_AUTH` is moved into `fab` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:49:1
   |
49 | CLIENT_AUTH
   | ^^^^^^^^^^^
help: Install `apache-airflow-providers-fab>=1.0.0` and use `CLIENT_AUTH` from `airflow.providers.fab.auth_manager.api.auth.backend.kerberos_auth` instead.
   |
38 | from airflow.auth.managers.fab.api.auth.backend.kerberos_auth import (
   -     CLIENT_AUTH,
39 |     find_user,
--------------------------------------------------------------------------------
43 | )
44 + from airflow.providers.fab.auth_manager.api.auth.backend.kerberos_auth import CLIENT_AUTH
45 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.auth.managers.fab.api.auth.backend.kerberos_auth.find_user` is moved into `fab` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:51:1
   |
51 | find_user()
   | ^^^^^^^^^
help: Install `apache-airflow-providers-fab>=1.0.0` and use `find_user` from `airflow.providers.fab.auth_manager.api.auth.backend.kerberos_auth` instead.
   |
39 |     CLIENT_AUTH,
   -     find_user,
40 |     init_app,
41 |     log,
42 |     requires_authentication,
43 | )
44 + from airflow.providers.fab.auth_manager.api.auth.backend.kerberos_auth import find_user
45 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.auth.managers.fab.api.auth.backend.kerberos_auth.init_app` is moved into `fab` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:53:1
   |
53 | init_app()
   | ^^^^^^^^
help: Install `apache-airflow-providers-fab>=1.0.0` and use `init_app` from `airflow.providers.fab.auth_manager.api.auth.backend.kerberos_auth` instead.
   |
40 |     find_user,
   -     init_app,
41 |     log,
42 |     requires_authentication,
43 | )
44 + from airflow.providers.fab.auth_manager.api.auth.backend.kerberos_auth import init_app
45 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.auth.managers.fab.api.auth.backend.kerberos_auth.requires_authentication` is moved into `fab` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:55:1
   |
55 | requires_authentication()
   | ^^^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-fab>=1.0.0` and use `requires_authentication` from `airflow.providers.fab.auth_manager.api.auth.backend.kerberos_auth` instead.
   |
42 |     log,
   -     requires_authentication,
43 | )
44 + from airflow.providers.fab.auth_manager.api.auth.backend.kerberos_auth import requires_authentication
45 |
   |
note: This is an unsafe fix and may change runtime behavior
```

The FAB auth manager and security manager have provider replacements.

```py
from airflow.auth.managers.fab.fab_auth_manager import FabAuthManager
from airflow.auth.managers.fab.security_manager.override import (
    MAX_NUM_DATABASE_USER_SESSIONS,
    FabAirflowSecurityManagerOverride,
)

# snapshot: airflow3-moved-to-provider
FabAuthManager()
# snapshot: airflow3-moved-to-provider
MAX_NUM_DATABASE_USER_SESSIONS
# snapshot: airflow3-moved-to-provider
FabAirflowSecurityManagerOverride()

from airflow.www.security import FabAirflowSecurityManagerOverride

# snapshot: airflow3-moved-to-provider
FabAirflowSecurityManagerOverride()

```

```snapshot
error[AIR302]: `airflow.auth.managers.fab.fab_auth_manager.FabAuthManager` is moved into `fab` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:64:1
   |
64 | FabAuthManager()
   | ^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-fab>=1.0.0` and use `FabAuthManager` from `airflow.providers.fab.auth_manager.fab_auth_manager` instead.
   |
56 |
   - from airflow.auth.managers.fab.fab_auth_manager import FabAuthManager
57 | from airflow.auth.managers.fab.security_manager.override import (
58 |     MAX_NUM_DATABASE_USER_SESSIONS,
59 |     FabAirflowSecurityManagerOverride,
60 | )
61 + from airflow.providers.fab.auth_manager.fab_auth_manager import FabAuthManager
62 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.auth.managers.fab.security_manager.override.MAX_NUM_DATABASE_USER_SESSIONS` is moved into `fab` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:66:1
   |
66 | MAX_NUM_DATABASE_USER_SESSIONS
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-fab>=1.0.0` and use `MAX_NUM_DATABASE_USER_SESSIONS` from `airflow.providers.fab.auth_manager.security_manager.override` instead.
   |
58 | from airflow.auth.managers.fab.security_manager.override import (
   -     MAX_NUM_DATABASE_USER_SESSIONS,
59 |     FabAirflowSecurityManagerOverride,
60 | )
61 + from airflow.providers.fab.auth_manager.security_manager.override import MAX_NUM_DATABASE_USER_SESSIONS
62 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.auth.managers.fab.security_manager.override.FabAirflowSecurityManagerOverride` is moved into `fab` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:68:1
   |
68 | FabAirflowSecurityManagerOverride()
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-fab>=1.0.0` and use `FabAirflowSecurityManagerOverride` from `airflow.providers.fab.auth_manager.security_manager.override` instead.
   |
59 |     MAX_NUM_DATABASE_USER_SESSIONS,
   -     FabAirflowSecurityManagerOverride,
60 | )
61 + from airflow.providers.fab.auth_manager.security_manager.override import FabAirflowSecurityManagerOverride
62 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.www.security.FabAirflowSecurityManagerOverride` is moved into `fab` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:73:1
   |
73 | FabAirflowSecurityManagerOverride()
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-fab>=1.0.0` and use `FabAirflowSecurityManagerOverride` from `airflow.providers.fab.auth_manager.security_manager.override` instead.
   |
69 |
   - from airflow.www.security import FabAirflowSecurityManagerOverride
70 + from airflow.providers.fab.auth_manager.security_manager.override import FabAirflowSecurityManagerOverride
71 |
   |
note: This is an unsafe fix and may change runtime behavior
```

## HDFS

The WebHDFS hook and sensor moved to the HDFS provider.

```py
from __future__ import annotations

from airflow.hooks.webhdfs_hook import WebHDFSHook
from airflow.sensors.web_hdfs_sensor import WebHdfsSensor

# snapshot: airflow3-moved-to-provider
WebHDFSHook()
# snapshot: airflow3-moved-to-provider
WebHdfsSensor()

```

```snapshot
error[AIR302]: `airflow.hooks.webhdfs_hook.WebHDFSHook` is moved into `apache-hdfs` provider in Airflow 3.0;
 --> src/mdtest_snippet.py:7:1
  |
7 | WebHDFSHook()
  | ^^^^^^^^^^^
help: Install `apache-airflow-providers-apache-hdfs>=1.0.0` and use `WebHDFSHook` from `airflow.providers.apache.hdfs.hooks.webhdfs` instead.
  |
2 |
  - from airflow.hooks.webhdfs_hook import WebHDFSHook
3 | from airflow.sensors.web_hdfs_sensor import WebHdfsSensor
4 + from airflow.providers.apache.hdfs.hooks.webhdfs import WebHDFSHook
5 |
  |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.sensors.web_hdfs_sensor.WebHdfsSensor` is moved into `apache-hdfs` provider in Airflow 3.0;
 --> src/mdtest_snippet.py:9:1
  |
9 | WebHdfsSensor()
  | ^^^^^^^^^^^^^
help: Install `apache-airflow-providers-apache-hdfs>=1.0.0` and use `WebHdfsSensor` from `airflow.providers.apache.hdfs.sensors.web_hdfs` instead.
  |
3 | from airflow.hooks.webhdfs_hook import WebHDFSHook
  - from airflow.sensors.web_hdfs_sensor import WebHdfsSensor
4 + from airflow.providers.apache.hdfs.sensors.web_hdfs import WebHdfsSensor
5 |
  |
note: This is an unsafe fix and may change runtime behavior
```

## Hive

Hive hooks and queue priorities moved to the Hive provider.

```py
from __future__ import annotations

from airflow.hooks.hive_hooks import (
    HIVE_QUEUE_PRIORITIES,
    HiveCliHook,
    HiveMetastoreHook,
    HiveServer2Hook,
)
from airflow.macros.hive import (
    closest_ds_partition,
    max_partition,
)
from airflow.operators.hive_operator import HiveOperator
from airflow.operators.hive_stats_operator import HiveStatsCollectionOperator
from airflow.operators.hive_to_mysql import HiveToMySqlOperator
from airflow.operators.hive_to_samba_operator import HiveToSambaOperator

# snapshot: airflow3-moved-to-provider
HIVE_QUEUE_PRIORITIES
# snapshot: airflow3-moved-to-provider
HiveCliHook()
# snapshot: airflow3-moved-to-provider
HiveMetastoreHook()
# snapshot: airflow3-moved-to-provider
HiveServer2Hook()

```

```snapshot
error[AIR302]: `airflow.hooks.hive_hooks.HIVE_QUEUE_PRIORITIES` is moved into `apache-hive` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:19:1
   |
19 | HIVE_QUEUE_PRIORITIES
   | ^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-apache-hive>=1.0.0` and use `HIVE_QUEUE_PRIORITIES` from `airflow.providers.apache.hive.hooks.hive` instead.
   |
3  | from airflow.hooks.hive_hooks import (
   -     HIVE_QUEUE_PRIORITIES,
4  |     HiveCliHook,
--------------------------------------------------------------------------------
15 | from airflow.operators.hive_to_samba_operator import HiveToSambaOperator
16 + from airflow.providers.apache.hive.hooks.hive import HIVE_QUEUE_PRIORITIES
17 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.hooks.hive_hooks.HiveCliHook` is moved into `apache-hive` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:21:1
   |
21 | HiveCliHook()
   | ^^^^^^^^^^^
help: Install `apache-airflow-providers-apache-hive>=1.0.0` and use `HiveCliHook` from `airflow.providers.apache.hive.hooks.hive` instead.
   |
4  |     HIVE_QUEUE_PRIORITIES,
   -     HiveCliHook,
5  |     HiveMetastoreHook,
--------------------------------------------------------------------------------
15 | from airflow.operators.hive_to_samba_operator import HiveToSambaOperator
16 + from airflow.providers.apache.hive.hooks.hive import HiveCliHook
17 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.hooks.hive_hooks.HiveMetastoreHook` is moved into `apache-hive` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:23:1
   |
23 | HiveMetastoreHook()
   | ^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-apache-hive>=1.0.0` and use `HiveMetastoreHook` from `airflow.providers.apache.hive.hooks.hive` instead.
   |
5  |     HiveCliHook,
   -     HiveMetastoreHook,
6  |     HiveServer2Hook,
--------------------------------------------------------------------------------
15 | from airflow.operators.hive_to_samba_operator import HiveToSambaOperator
16 + from airflow.providers.apache.hive.hooks.hive import HiveMetastoreHook
17 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.hooks.hive_hooks.HiveServer2Hook` is moved into `apache-hive` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:25:1
   |
25 | HiveServer2Hook()
   | ^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-apache-hive>=1.0.0` and use `HiveServer2Hook` from `airflow.providers.apache.hive.hooks.hive` instead.
   |
6  |     HiveMetastoreHook,
   -     HiveServer2Hook,
7  | )
--------------------------------------------------------------------------------
15 | from airflow.operators.hive_to_samba_operator import HiveToSambaOperator
16 + from airflow.providers.apache.hive.hooks.hive import HiveServer2Hook
17 |
   |
note: This is an unsafe fix and may change runtime behavior
```

Hive partition macros and operators moved with them.

```py
# snapshot: airflow3-moved-to-provider
closest_ds_partition()
# snapshot: airflow3-moved-to-provider
max_partition()

# snapshot: airflow3-moved-to-provider
HiveOperator()
# snapshot: airflow3-moved-to-provider
HiveStatsCollectionOperator()
# snapshot: airflow3-moved-to-provider
HiveToMySqlOperator()
# snapshot: airflow3-moved-to-provider
HiveToSambaOperator()


```

```snapshot
error[AIR302]: `airflow.macros.hive.closest_ds_partition` is moved into `apache-hive` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:28:1
   |
28 | closest_ds_partition()
   | ^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-apache-hive>=5.1.0` and use `closest_ds_partition` from `airflow.providers.apache.hive.macros.hive` instead.
   |
9  | from airflow.macros.hive import (
   -     closest_ds_partition,
10 |     max_partition,
--------------------------------------------------------------------------------
15 | from airflow.operators.hive_to_samba_operator import HiveToSambaOperator
16 + from airflow.providers.apache.hive.macros.hive import closest_ds_partition
17 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.macros.hive.max_partition` is moved into `apache-hive` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:30:1
   |
30 | max_partition()
   | ^^^^^^^^^^^^^
help: Install `apache-airflow-providers-apache-hive>=5.1.0` and use `max_partition` from `airflow.providers.apache.hive.macros.hive` instead.
   |
10 |     closest_ds_partition,
   -     max_partition,
11 | )
--------------------------------------------------------------------------------
15 | from airflow.operators.hive_to_samba_operator import HiveToSambaOperator
16 + from airflow.providers.apache.hive.macros.hive import max_partition
17 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.hive_operator.HiveOperator` is moved into `apache-hive` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:33:1
   |
33 | HiveOperator()
   | ^^^^^^^^^^^^
help: Install `apache-airflow-providers-apache-hive>=1.0.0` and use `HiveOperator` from `airflow.providers.apache.hive.operators.hive` instead.
   |
12 | )
   - from airflow.operators.hive_operator import HiveOperator
13 | from airflow.operators.hive_stats_operator import HiveStatsCollectionOperator
14 | from airflow.operators.hive_to_mysql import HiveToMySqlOperator
15 | from airflow.operators.hive_to_samba_operator import HiveToSambaOperator
16 + from airflow.providers.apache.hive.operators.hive import HiveOperator
17 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.hive_stats_operator.HiveStatsCollectionOperator` is moved into `apache-hive` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:35:1
   |
35 | HiveStatsCollectionOperator()
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-apache-hive>=1.0.0` and use `HiveStatsCollectionOperator` from `airflow.providers.apache.hive.operators.hive_stats` instead.
   |
13 | from airflow.operators.hive_operator import HiveOperator
   - from airflow.operators.hive_stats_operator import HiveStatsCollectionOperator
14 | from airflow.operators.hive_to_mysql import HiveToMySqlOperator
15 | from airflow.operators.hive_to_samba_operator import HiveToSambaOperator
16 + from airflow.providers.apache.hive.operators.hive_stats import HiveStatsCollectionOperator
17 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.hive_to_mysql.HiveToMySqlOperator` is moved into `apache-hive` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:37:1
   |
37 | HiveToMySqlOperator()
   | ^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-apache-hive>=1.0.0` and use `HiveToMySqlOperator` from `airflow.providers.apache.hive.transfers.hive_to_mysql` instead.
   |
14 | from airflow.operators.hive_stats_operator import HiveStatsCollectionOperator
   - from airflow.operators.hive_to_mysql import HiveToMySqlOperator
15 | from airflow.operators.hive_to_samba_operator import HiveToSambaOperator
16 + from airflow.providers.apache.hive.transfers.hive_to_mysql import HiveToMySqlOperator
17 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.hive_to_samba_operator.HiveToSambaOperator` is moved into `apache-hive` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:39:1
   |
39 | HiveToSambaOperator()
   | ^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-apache-hive>=1.0.0` and use `HiveToSambaOperator` from `airflow.providers.apache.hive.transfers.hive_to_samba` instead.
   |
15 | from airflow.operators.hive_to_mysql import HiveToMySqlOperator
   - from airflow.operators.hive_to_samba_operator import HiveToSambaOperator
16 + from airflow.providers.apache.hive.transfers.hive_to_samba import HiveToSambaOperator
17 |
   |
note: This is an unsafe fix and may change runtime behavior
```

Historical transfer names have individual provider replacements.

```py
from airflow.operators.hive_to_mysql import HiveToMySqlTransfer

# snapshot: airflow3-moved-to-provider
HiveToMySqlTransfer()

from airflow.operators.mysql_to_hive import MySqlToHiveOperator

# snapshot: airflow3-moved-to-provider
MySqlToHiveOperator()

from airflow.operators.mysql_to_hive import MySqlToHiveTransfer

# snapshot: airflow3-moved-to-provider
MySqlToHiveTransfer()

from airflow.operators.mssql_to_hive import MsSqlToHiveOperator

# snapshot: airflow3-moved-to-provider
MsSqlToHiveOperator()

from airflow.operators.mssql_to_hive import MsSqlToHiveTransfer

# snapshot: airflow3-moved-to-provider
MsSqlToHiveTransfer()

from airflow.operators.s3_to_hive_operator import S3ToHiveOperator

# snapshot: airflow3-moved-to-provider
S3ToHiveOperator()

from airflow.operators.s3_to_hive_operator import S3ToHiveTransfer

# snapshot: airflow3-moved-to-provider
S3ToHiveTransfer()

```

```snapshot
error[AIR302]: `airflow.operators.hive_to_mysql.HiveToMySqlTransfer` is moved into `apache-hive` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:45:1
   |
45 | HiveToMySqlTransfer()
   | ^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-apache-hive>=1.0.0` and use `HiveToMySqlOperator` from `airflow.providers.apache.hive.transfers.hive_to_mysql` instead.
   |
42 | from airflow.operators.hive_to_mysql import HiveToMySqlTransfer
43 + from airflow.providers.apache.hive.transfers.hive_to_mysql import HiveToMySqlOperator
44 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.mysql_to_hive.MySqlToHiveOperator` is moved into `apache-hive` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:50:1
   |
50 | MySqlToHiveOperator()
   | ^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-apache-hive>=1.0.0` and use `MySqlToHiveOperator` from `airflow.providers.apache.hive.transfers.mysql_to_hive` instead.
   |
46 |
   - from airflow.operators.mysql_to_hive import MySqlToHiveOperator
47 + from airflow.providers.apache.hive.transfers.mysql_to_hive import MySqlToHiveOperator
48 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.mysql_to_hive.MySqlToHiveTransfer` is moved into `apache-hive` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:55:1
   |
55 | MySqlToHiveTransfer()
   | ^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-apache-hive>=1.0.0` and use `MySqlToHiveOperator` from `airflow.providers.apache.hive.transfers.mysql_to_hive` instead.
   |
52 | from airflow.operators.mysql_to_hive import MySqlToHiveTransfer
53 + from airflow.providers.apache.hive.transfers.mysql_to_hive import MySqlToHiveOperator
54 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.mssql_to_hive.MsSqlToHiveOperator` is moved into `apache-hive` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:60:1
   |
60 | MsSqlToHiveOperator()
   | ^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-apache-hive>=1.0.0` and use `MsSqlToHiveOperator` from `airflow.providers.apache.hive.transfers.mssql_to_hive` instead.
   |
56 |
   - from airflow.operators.mssql_to_hive import MsSqlToHiveOperator
57 + from airflow.providers.apache.hive.transfers.mssql_to_hive import MsSqlToHiveOperator
58 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.mssql_to_hive.MsSqlToHiveTransfer` is moved into `apache-hive` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:65:1
   |
65 | MsSqlToHiveTransfer()
   | ^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-apache-hive>=1.0.0` and use `MsSqlToHiveOperator` from `airflow.providers.apache.hive.transfers.mssql_to_hive` instead.
   |
62 | from airflow.operators.mssql_to_hive import MsSqlToHiveTransfer
63 + from airflow.providers.apache.hive.transfers.mssql_to_hive import MsSqlToHiveOperator
64 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.s3_to_hive_operator.S3ToHiveOperator` is moved into `apache-hive` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:70:1
   |
70 | S3ToHiveOperator()
   | ^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-apache-hive>=1.0.0` and use `S3ToHiveOperator` from `airflow.providers.apache.hive.transfers.s3_to_hive` instead.
   |
66 |
   - from airflow.operators.s3_to_hive_operator import S3ToHiveOperator
67 + from airflow.providers.apache.hive.transfers.s3_to_hive import S3ToHiveOperator
68 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.s3_to_hive_operator.S3ToHiveTransfer` is moved into `apache-hive` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:75:1
   |
75 | S3ToHiveTransfer()
   | ^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-apache-hive>=1.0.0` and use `S3ToHiveOperator` from `airflow.providers.apache.hive.transfers.s3_to_hive` instead.
   |
72 | from airflow.operators.s3_to_hive_operator import S3ToHiveTransfer
73 + from airflow.providers.apache.hive.transfers.s3_to_hive import S3ToHiveOperator
74 |
   |
note: This is an unsafe fix and may change runtime behavior
```

The Hive partition sensors also moved.

```py
from airflow.sensors.hive_partition_sensor import HivePartitionSensor

# snapshot: airflow3-moved-to-provider
HivePartitionSensor()

from airflow.sensors.metastore_partition_sensor import MetastorePartitionSensor

# snapshot: airflow3-moved-to-provider
MetastorePartitionSensor()

from airflow.sensors.named_hive_partition_sensor import NamedHivePartitionSensor

# snapshot: airflow3-moved-to-provider
NamedHivePartitionSensor()

```

```snapshot
error[AIR302]: `airflow.sensors.hive_partition_sensor.HivePartitionSensor` is moved into `apache-hive` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:80:1
   |
80 | HivePartitionSensor()
   | ^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-apache-hive>=1.0.0` and use `HivePartitionSensor` from `airflow.providers.apache.hive.sensors.hive_partition` instead.
   |
76 |
   - from airflow.sensors.hive_partition_sensor import HivePartitionSensor
77 + from airflow.providers.apache.hive.sensors.hive_partition import HivePartitionSensor
78 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.sensors.metastore_partition_sensor.MetastorePartitionSensor` is moved into `apache-hive` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:85:1
   |
85 | MetastorePartitionSensor()
   | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-apache-hive>=1.0.0` and use `MetastorePartitionSensor` from `airflow.providers.apache.hive.sensors.metastore_partition` instead.
   |
81 |
   - from airflow.sensors.metastore_partition_sensor import MetastorePartitionSensor
82 + from airflow.providers.apache.hive.sensors.metastore_partition import MetastorePartitionSensor
83 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.sensors.named_hive_partition_sensor.NamedHivePartitionSensor` is moved into `apache-hive` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:90:1
   |
90 | NamedHivePartitionSensor()
   | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-apache-hive>=1.0.0` and use `NamedHivePartitionSensor` from `airflow.providers.apache.hive.sensors.named_hive_partition` instead.
   |
86 |
   - from airflow.sensors.named_hive_partition_sensor import NamedHivePartitionSensor
87 + from airflow.providers.apache.hive.sensors.named_hive_partition import NamedHivePartitionSensor
88 |
   |
note: This is an unsafe fix and may change runtime behavior
```

## HTTP

The HTTP hook and sensor imports have unsafe moves. The renamed HTTP operator receives a safe
import-and-reference replacement.

```py
from __future__ import annotations

from airflow.hooks.http_hook import HttpHook
from airflow.operators.http_operator import SimpleHttpOperator
from airflow.sensors.http_sensor import HttpSensor

# snapshot: airflow3-moved-to-provider
HttpHook()
# snapshot: airflow3-moved-to-provider
SimpleHttpOperator()
# snapshot: airflow3-moved-to-provider
HttpSensor()

```

```snapshot
error[AIR302]: `airflow.hooks.http_hook.HttpHook` is moved into `http` provider in Airflow 3.0;
 --> src/mdtest_snippet.py:8:1
  |
8 | HttpHook()
  | ^^^^^^^^
help: Install `apache-airflow-providers-http>=1.0.0` and use `HttpHook` from `airflow.providers.http.hooks.http` instead.
  |
2 |
  - from airflow.hooks.http_hook import HttpHook
3 | from airflow.operators.http_operator import SimpleHttpOperator
4 | from airflow.sensors.http_sensor import HttpSensor
5 + from airflow.providers.http.hooks.http import HttpHook
6 |
  |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.http_operator.SimpleHttpOperator` is moved into `http` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:10:1
   |
10 | SimpleHttpOperator()
   | ^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-http>=5.0.0` and use `HttpOperator` from `airflow.providers.http.operators.http` instead.
   |
5  | from airflow.sensors.http_sensor import HttpSensor
6  + from airflow.providers.http.operators.http import HttpOperator
7  |
8  | # snapshot: airflow3-moved-to-provider
9  | HttpHook()
10 | # snapshot: airflow3-moved-to-provider
   - SimpleHttpOperator()
11 + HttpOperator()
12 | # snapshot: airflow3-moved-to-provider
   |


error[AIR302]: `airflow.sensors.http_sensor.HttpSensor` is moved into `http` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:12:1
   |
12 | HttpSensor()
   | ^^^^^^^^^^
help: Install `apache-airflow-providers-http>=1.0.0` and use `HttpSensor` from `airflow.providers.http.sensors.http` instead.
  |
4 | from airflow.operators.http_operator import SimpleHttpOperator
  - from airflow.sensors.http_sensor import HttpSensor
5 + from airflow.providers.http.sensors.http import HttpSensor
6 |
  |
note: This is an unsafe fix and may change runtime behavior
```

## JDBC

The JDBC hook and its `jaydebeapi` reference moved to the JDBC provider.

```py
from __future__ import annotations

from airflow.hooks.jdbc_hook import (
    JdbcHook,
    jaydebeapi,
)

# snapshot: airflow3-moved-to-provider
JdbcHook()
# snapshot: airflow3-moved-to-provider
jaydebeapi()

```

```snapshot
error[AIR302]: `airflow.hooks.jdbc_hook.JdbcHook` is moved into `jdbc` provider in Airflow 3.0;
 --> src/mdtest_snippet.py:9:1
  |
9 | JdbcHook()
  | ^^^^^^^^
help: Install `apache-airflow-providers-jdbc>=1.0.0` and use `JdbcHook` from `airflow.providers.jdbc.hooks.jdbc` instead.
  |
3 | from airflow.hooks.jdbc_hook import (
  -     JdbcHook,
4 |     jaydebeapi,
5 | )
6 + from airflow.providers.jdbc.hooks.jdbc import JdbcHook
7 |
  |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.hooks.jdbc_hook.jaydebeapi` is moved into `jdbc` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:11:1
   |
11 | jaydebeapi()
   | ^^^^^^^^^^
help: Install `apache-airflow-providers-jdbc>=1.0.0` and use `jaydebeapi` from `airflow.providers.jdbc.hooks.jdbc` instead.
  |
4 |     JdbcHook,
  -     jaydebeapi,
5 | )
6 + from airflow.providers.jdbc.hooks.jdbc import jaydebeapi
7 |
  |
note: This is an unsafe fix and may change runtime behavior
```

## Kubernetes

Kubernetes executor constants moved to the Kubernetes provider.

```py
from __future__ import annotations

from airflow.executors.kubernetes_executor_types import (
    ALL_NAMESPACES,
    POD_EXECUTOR_DONE_KEY,
)
from airflow.kubernetes.k8s_model import (
    K8SModel,
    append_to_pod,
)
from airflow.kubernetes.kube_client import (
    _disable_verify_ssl,
    _enable_tcp_keepalive,
    get_kube_client,
)
from airflow.kubernetes.kubernetes_helper_functions import (
    add_pod_suffix,
    annotations_for_logging_task_metadata,
    create_pod_id,
)

# snapshot: airflow3-moved-to-provider
ALL_NAMESPACES
# snapshot: airflow3-moved-to-provider
POD_EXECUTOR_DONE_KEY

```

```snapshot
error[AIR302]: `airflow.executors.kubernetes_executor_types.ALL_NAMESPACES` is moved into `cncf-kubernetes` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:23:1
   |
23 | ALL_NAMESPACES
   | ^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=7.4.0` and use `ALL_NAMESPACES` from `airflow.providers.cncf.kubernetes.executors.kubernetes_executor_types` instead.
   |
3  | from airflow.executors.kubernetes_executor_types import (
   -     ALL_NAMESPACES,
4  |     POD_EXECUTOR_DONE_KEY,
--------------------------------------------------------------------------------
19 | )
20 + from airflow.providers.cncf.kubernetes.executors.kubernetes_executor_types import ALL_NAMESPACES
21 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.executors.kubernetes_executor_types.POD_EXECUTOR_DONE_KEY` is moved into `cncf-kubernetes` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:25:1
   |
25 | POD_EXECUTOR_DONE_KEY
   | ^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=7.4.0` and use `POD_EXECUTOR_DONE_KEY` from `airflow.providers.cncf.kubernetes.executors.kubernetes_executor_types` instead.
   |
4  |     ALL_NAMESPACES,
   -     POD_EXECUTOR_DONE_KEY,
5  | )
--------------------------------------------------------------------------------
19 | )
20 + from airflow.providers.cncf.kubernetes.executors.kubernetes_executor_types import POD_EXECUTOR_DONE_KEY
21 |
   |
note: This is an unsafe fix and may change runtime behavior
```

Kubernetes model, client, and helper functions have provider replacements.

```py
# snapshot: airflow3-moved-to-provider
K8SModel()
# snapshot: airflow3-moved-to-provider
append_to_pod()

# snapshot: airflow3-moved-to-provider
_disable_verify_ssl()
# snapshot: airflow3-moved-to-provider
_enable_tcp_keepalive()
# snapshot: airflow3-moved-to-provider
get_kube_client()

# snapshot: airflow3-moved-to-provider
add_pod_suffix()
# snapshot: airflow3-moved-to-provider
annotations_for_logging_task_metadata()
# snapshot: airflow3-moved-to-provider
create_pod_id()


```

```snapshot
error[AIR302]: `airflow.kubernetes.k8s_model.K8SModel` is moved into `cncf-kubernetes` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:28:1
   |
28 | K8SModel()
   | ^^^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=7.4.0` and use `K8SModel` from `airflow.providers.cncf.kubernetes.k8s_model` instead.
   |
7  | from airflow.kubernetes.k8s_model import (
   -     K8SModel,
8  |     append_to_pod,
--------------------------------------------------------------------------------
19 | )
20 + from airflow.providers.cncf.kubernetes.k8s_model import K8SModel
21 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.kubernetes.k8s_model.append_to_pod` is moved into `cncf-kubernetes` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:30:1
   |
30 | append_to_pod()
   | ^^^^^^^^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=7.4.0` and use `append_to_pod` from `airflow.providers.cncf.kubernetes.k8s_model` instead.
   |
8  |     K8SModel,
   -     append_to_pod,
9  | )
--------------------------------------------------------------------------------
19 | )
20 + from airflow.providers.cncf.kubernetes.k8s_model import append_to_pod
21 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.kubernetes.kube_client._disable_verify_ssl` is moved into `cncf-kubernetes` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:33:1
   |
33 | _disable_verify_ssl()
   | ^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=7.4.0` and use `_disable_verify_ssl` from `airflow.providers.cncf.kubernetes.kube_client` instead.
   |
11 | from airflow.kubernetes.kube_client import (
   -     _disable_verify_ssl,
12 |     _enable_tcp_keepalive,
--------------------------------------------------------------------------------
19 | )
20 + from airflow.providers.cncf.kubernetes.kube_client import _disable_verify_ssl
21 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.kubernetes.kube_client._enable_tcp_keepalive` is moved into `cncf-kubernetes` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:35:1
   |
35 | _enable_tcp_keepalive()
   | ^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=7.4.0` and use `_enable_tcp_keepalive` from `airflow.providers.cncf.kubernetes.kube_client` instead.
   |
12 |     _disable_verify_ssl,
   -     _enable_tcp_keepalive,
13 |     get_kube_client,
--------------------------------------------------------------------------------
19 | )
20 + from airflow.providers.cncf.kubernetes.kube_client import _enable_tcp_keepalive
21 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.kubernetes.kube_client.get_kube_client` is moved into `cncf-kubernetes` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:37:1
   |
37 | get_kube_client()
   | ^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=7.4.0` and use `get_kube_client` from `airflow.providers.cncf.kubernetes.kube_client` instead.
   |
13 |     _enable_tcp_keepalive,
   -     get_kube_client,
14 | )
--------------------------------------------------------------------------------
19 | )
20 + from airflow.providers.cncf.kubernetes.kube_client import get_kube_client
21 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.kubernetes.kubernetes_helper_functions.add_pod_suffix` is moved into `cncf-kubernetes` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:40:1
   |
40 | add_pod_suffix()
   | ^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=10.0.0` and use `add_unique_suffix` from `airflow.providers.cncf.kubernetes.kubernetes_helper_functions` instead.
   |
20 | )
21 + from airflow.providers.cncf.kubernetes.kubernetes_helper_functions import add_unique_suffix
22 |
--------------------------------------------------------------------------------
40 | # snapshot: airflow3-moved-to-provider
   - add_pod_suffix()
41 + add_unique_suffix()
42 | # snapshot: airflow3-moved-to-provider
   |


error[AIR302]: `airflow.kubernetes.kubernetes_helper_functions.annotations_for_logging_task_metadata` is moved into `cncf-kubernetes` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:42:1
   |
42 | annotations_for_logging_task_metadata()
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=7.4.0` and use `annotations_for_logging_task_metadata` from `airflow.providers.cncf.kubernetes.kubernetes_helper_functions` instead.
   |
17 |     add_pod_suffix,
   -     annotations_for_logging_task_metadata,
18 |     create_pod_id,
19 | )
20 + from airflow.providers.cncf.kubernetes.kubernetes_helper_functions import annotations_for_logging_task_metadata
21 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.kubernetes.kubernetes_helper_functions.create_pod_id` is moved into `cncf-kubernetes` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:44:1
   |
44 | create_pod_id()
   | ^^^^^^^^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=10.0.0` and use `create_unique_id` from `airflow.providers.cncf.kubernetes.kubernetes_helper_functions` instead.
   |
20 | )
21 + from airflow.providers.cncf.kubernetes.kubernetes_helper_functions import create_unique_id
22 |
--------------------------------------------------------------------------------
44 | # snapshot: airflow3-moved-to-provider
   - create_pod_id()
45 + create_unique_id()
46 |
   |
```

Pod generator classes and helper functions are mapped individually.

```py
from airflow.kubernetes.pod_generator import (
    PodDefaults,
    PodGenerator,
    add_pod_suffix,
    datetime_to_label_safe_datestring,
    extend_object_field,
    label_safe_datestring_to_datetime,
    make_safe_label_value,
    merge_objects,
    rand_str,
)

# snapshot: airflow3-moved-to-provider
PodDefaults()
# snapshot: airflow3-moved-to-provider
PodGenerator()
# snapshot: airflow3-moved-to-provider
add_pod_suffix()
# snapshot: airflow3-moved-to-provider
datetime_to_label_safe_datestring()
# snapshot: airflow3-moved-to-provider
extend_object_field()
# snapshot: airflow3-moved-to-provider
label_safe_datestring_to_datetime()
# snapshot: airflow3-moved-to-provider
make_safe_label_value()
# snapshot: airflow3-moved-to-provider
merge_objects()
# snapshot: airflow3-moved-to-provider
rand_str()

```

```snapshot
error[AIR302]: `airflow.kubernetes.pod_generator.PodDefaults` is moved into `cncf-kubernetes` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:60:1
   |
60 | PodDefaults()
   | ^^^^^^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=7.4.0` and use `PodDefaults` from `airflow.providers.cncf.kubernetes.utils.xcom_sidecar` instead.
   |
47 | from airflow.kubernetes.pod_generator import (
   -     PodDefaults,
48 |     PodGenerator,
--------------------------------------------------------------------------------
56 | )
57 + from airflow.providers.cncf.kubernetes.utils.xcom_sidecar import PodDefaults
58 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.kubernetes.pod_generator.PodGenerator` is moved into `cncf-kubernetes` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:62:1
   |
62 | PodGenerator()
   | ^^^^^^^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=7.4.0` and use `PodGenerator` from `airflow.providers.cncf.kubernetes.pod_generator` instead.
   |
48 |     PodDefaults,
   -     PodGenerator,
49 |     add_pod_suffix,
--------------------------------------------------------------------------------
56 | )
57 + from airflow.providers.cncf.kubernetes.pod_generator import PodGenerator
58 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.kubernetes.pod_generator.add_pod_suffix` is moved into `cncf-kubernetes` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:64:1
   |
64 | add_pod_suffix()
   | ^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=10.0.0` and use `add_unique_suffix` from `airflow.providers.cncf.kubernetes.kubernetes_helper_functions` instead.
   |
57 | )
58 + from airflow.providers.cncf.kubernetes.kubernetes_helper_functions import add_unique_suffix
59 |
--------------------------------------------------------------------------------
64 | # snapshot: airflow3-moved-to-provider
   - add_pod_suffix()
65 + add_unique_suffix()
66 | # snapshot: airflow3-moved-to-provider
   |


error[AIR302]: `airflow.kubernetes.pod_generator.datetime_to_label_safe_datestring` is moved into `cncf-kubernetes` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:66:1
   |
66 | datetime_to_label_safe_datestring()
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=7.4.0` and use `datetime_to_label_safe_datestring` from `airflow.providers.cncf.kubernetes.pod_generator` instead.
   |
50 |     add_pod_suffix,
   -     datetime_to_label_safe_datestring,
51 |     extend_object_field,
--------------------------------------------------------------------------------
56 | )
57 + from airflow.providers.cncf.kubernetes.pod_generator import datetime_to_label_safe_datestring
58 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.kubernetes.pod_generator.extend_object_field` is moved into `cncf-kubernetes` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:68:1
   |
68 | extend_object_field()
   | ^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=7.4.0` and use `extend_object_field` from `airflow.providers.cncf.kubernetes.pod_generator` instead.
   |
51 |     datetime_to_label_safe_datestring,
   -     extend_object_field,
52 |     label_safe_datestring_to_datetime,
--------------------------------------------------------------------------------
56 | )
57 + from airflow.providers.cncf.kubernetes.pod_generator import extend_object_field
58 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.kubernetes.pod_generator.label_safe_datestring_to_datetime` is moved into `cncf-kubernetes` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:70:1
   |
70 | label_safe_datestring_to_datetime()
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=7.4.0` and use `label_safe_datestring_to_datetime` from `airflow.providers.cncf.kubernetes.pod_generator` instead.
   |
52 |     extend_object_field,
   -     label_safe_datestring_to_datetime,
53 |     make_safe_label_value,
54 |     merge_objects,
55 |     rand_str,
56 | )
57 + from airflow.providers.cncf.kubernetes.pod_generator import label_safe_datestring_to_datetime
58 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.kubernetes.pod_generator.make_safe_label_value` is moved into `cncf-kubernetes` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:72:1
   |
72 | make_safe_label_value()
   | ^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=7.4.0` and use `make_safe_label_value` from `airflow.providers.cncf.kubernetes.pod_generator` instead.
   |
53 |     label_safe_datestring_to_datetime,
   -     make_safe_label_value,
54 |     merge_objects,
55 |     rand_str,
56 | )
57 + from airflow.providers.cncf.kubernetes.pod_generator import make_safe_label_value
58 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.kubernetes.pod_generator.merge_objects` is moved into `cncf-kubernetes` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:74:1
   |
74 | merge_objects()
   | ^^^^^^^^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=7.4.0` and use `merge_objects` from `airflow.providers.cncf.kubernetes.pod_generator` instead.
   |
54 |     make_safe_label_value,
   -     merge_objects,
55 |     rand_str,
56 | )
57 + from airflow.providers.cncf.kubernetes.pod_generator import merge_objects
58 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.kubernetes.pod_generator.rand_str` is moved into `cncf-kubernetes` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:76:1
   |
76 | rand_str()
   | ^^^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=7.4.0` and use `rand_str` from `airflow.providers.cncf.kubernetes.kubernetes_helper_functions` instead.
   |
55 |     merge_objects,
   -     rand_str,
56 | )
57 + from airflow.providers.cncf.kubernetes.kubernetes_helper_functions import rand_str
58 |
   |
note: This is an unsafe fix and may change runtime behavior
```

Deprecated generator and launcher imports are still recognized.

```py
from airflow.kubernetes.pod_generator_deprecated import (
    PodDefaults,
    PodGenerator,
    make_safe_label_value,
)
from airflow.kubernetes.pod_launcher import (
    PodLauncher,
    PodStatus,
)

# snapshot: airflow3-moved-to-provider
PodDefaults()
# snapshot: airflow3-moved-to-provider
PodGenerator()
# snapshot: airflow3-moved-to-provider
make_safe_label_value()

# snapshot: airflow3-moved-to-provider
PodLauncher()
# snapshot: airflow3-moved-to-provider
PodStatus()

```

```snapshot
error[AIR302]: `airflow.kubernetes.pod_generator_deprecated.PodDefaults` is moved into `cncf-kubernetes` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:89:1
   |
89 | PodDefaults()
   | ^^^^^^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=7.4.0` and use `PodDefaults` from `airflow.providers.cncf.kubernetes.utils.xcom_sidecar` instead.
   |
78 | from airflow.kubernetes.pod_generator_deprecated import (
   -     PodDefaults,
79 |     PodGenerator,
--------------------------------------------------------------------------------
85 | )
86 + from airflow.providers.cncf.kubernetes.utils.xcom_sidecar import PodDefaults
87 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.kubernetes.pod_generator_deprecated.PodGenerator` is moved into `cncf-kubernetes` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:91:1
   |
91 | PodGenerator()
   | ^^^^^^^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=7.4.0` and use `PodGenerator` from `airflow.providers.cncf.kubernetes.pod_generator` instead.
   |
79 |     PodDefaults,
   -     PodGenerator,
80 |     make_safe_label_value,
--------------------------------------------------------------------------------
85 | )
86 + from airflow.providers.cncf.kubernetes.pod_generator import PodGenerator
87 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.kubernetes.pod_generator_deprecated.make_safe_label_value` is moved into `cncf-kubernetes` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:93:1
   |
93 | make_safe_label_value()
   | ^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=7.4.0` and use `make_safe_label_value` from `airflow.providers.cncf.kubernetes.pod_generator` instead.
   |
80 |     PodGenerator,
   -     make_safe_label_value,
81 | )
--------------------------------------------------------------------------------
85 | )
86 + from airflow.providers.cncf.kubernetes.pod_generator import make_safe_label_value
87 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.kubernetes.pod_launcher.PodLauncher` is moved into `cncf-kubernetes` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:96:1
   |
96 | PodLauncher()
   | ^^^^^^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=3.0.0` and use `PodManager` from `airflow.providers.cncf.kubernetes.utils.pod_manager` instead.
   |
86 | )
87 + from airflow.providers.cncf.kubernetes.utils.pod_manager import PodManager
88 |
--------------------------------------------------------------------------------
96 | # snapshot: airflow3-moved-to-provider
   - PodLauncher()
97 + PodManager()
98 | # snapshot: airflow3-moved-to-provider
   |


error[AIR302]: `airflow.kubernetes.pod_launcher.PodStatus` is moved into `cncf-kubernetes` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:98:1
   |
98 | PodStatus()
   | ^^^^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=3.0.0` and use `PodPhase` from ` airflow.providers.cncf.kubernetes.utils.pod_manager` instead.
    |
86  | )
87  + from  airflow.providers.cncf.kubernetes.utils.pod_manager import PodPhase
88  |
--------------------------------------------------------------------------------
98  | # snapshot: airflow3-moved-to-provider
    - PodStatus()
99  + PodPhase()
100 |
    |
```

Launcher, runtime information, secret, and volume classes moved too.

```py
from airflow.kubernetes.pod_launcher_deprecated import (
    PodDefaults,
    PodLauncher,
    PodStatus,
    get_kube_client,
)
from airflow.kubernetes.pod_runtime_info_env import PodRuntimeInfoEnv
from airflow.kubernetes.secret import (
    K8SModel,
    Secret,
)
from airflow.kubernetes.volume import Volume
from airflow.kubernetes.volume_mount import VolumeMount

# snapshot: airflow3-moved-to-provider
PodDefaults()
# snapshot: airflow3-moved-to-provider
PodLauncher()
# snapshot: airflow3-moved-to-provider
PodStatus()
# snapshot: airflow3-moved-to-provider
get_kube_client()

# snapshot: airflow3-moved-to-provider
PodRuntimeInfoEnv()
# snapshot: airflow3-moved-to-provider
K8SModel()
# snapshot: airflow3-moved-to-provider
Secret()
# snapshot: airflow3-moved-to-provider
Volume()
# snapshot: airflow3-moved-to-provider
VolumeMount()

```

```snapshot
error[AIR302]: `airflow.kubernetes.pod_launcher_deprecated.PodDefaults` is moved into `cncf-kubernetes` provider in Airflow 3.0;
   --> src/mdtest_snippet.py:115:1
    |
115 | PodDefaults()
    | ^^^^^^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=7.4.0` and use `PodDefaults` from `airflow.providers.cncf.kubernetes.utils.xcom_sidecar` instead.
    |
100 | from airflow.kubernetes.pod_launcher_deprecated import (
    -     PodDefaults,
101 |     PodLauncher,
--------------------------------------------------------------------------------
111 | from airflow.kubernetes.volume_mount import VolumeMount
112 + from airflow.providers.cncf.kubernetes.utils.xcom_sidecar import PodDefaults
113 |
    |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.kubernetes.pod_launcher_deprecated.PodLauncher` is moved into `cncf-kubernetes` provider in Airflow 3.0;
   --> src/mdtest_snippet.py:117:1
    |
117 | PodLauncher()
    | ^^^^^^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=3.0.0` and use `PodManager` from `airflow.providers.cncf.kubernetes.utils.pod_manager` instead.
    |
112 | from airflow.kubernetes.volume_mount import VolumeMount
113 + from airflow.providers.cncf.kubernetes.utils.pod_manager import PodManager
114 |
115 | # snapshot: airflow3-moved-to-provider
116 | PodDefaults()
117 | # snapshot: airflow3-moved-to-provider
    - PodLauncher()
118 + PodManager()
119 | # snapshot: airflow3-moved-to-provider
    |


error[AIR302]: `airflow.kubernetes.pod_launcher_deprecated.PodStatus` is moved into `cncf-kubernetes` provider in Airflow 3.0;
   --> src/mdtest_snippet.py:119:1
    |
119 | PodStatus()
    | ^^^^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=3.0.0` and use `PodPhase` from ` airflow.providers.cncf.kubernetes.utils.pod_manager` instead.
    |
112 | from airflow.kubernetes.volume_mount import VolumeMount
113 + from  airflow.providers.cncf.kubernetes.utils.pod_manager import PodPhase
114 |
--------------------------------------------------------------------------------
119 | # snapshot: airflow3-moved-to-provider
    - PodStatus()
120 + PodPhase()
121 | # snapshot: airflow3-moved-to-provider
    |


error[AIR302]: `airflow.kubernetes.pod_launcher_deprecated.get_kube_client` is moved into `cncf-kubernetes` provider in Airflow 3.0;
   --> src/mdtest_snippet.py:121:1
    |
121 | get_kube_client()
    | ^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=7.4.0` and use `get_kube_client` from `airflow.providers.cncf.kubernetes.kube_client` instead.
    |
103 |     PodStatus,
    -     get_kube_client,
104 | )
--------------------------------------------------------------------------------
111 | from airflow.kubernetes.volume_mount import VolumeMount
112 + from airflow.providers.cncf.kubernetes.kube_client import get_kube_client
113 |
    |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.kubernetes.pod_runtime_info_env.PodRuntimeInfoEnv` is moved into `cncf-kubernetes` provider in Airflow 3.0;
   --> src/mdtest_snippet.py:124:1
    |
124 | PodRuntimeInfoEnv()
    | ^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=7.4.0` and use `V1EnvVar` from `kubernetes.client.models` instead.
    |
112 | from airflow.kubernetes.volume_mount import VolumeMount
113 + from kubernetes.client.models import V1EnvVar
114 |
--------------------------------------------------------------------------------
124 | # snapshot: airflow3-moved-to-provider
    - PodRuntimeInfoEnv()
125 + V1EnvVar()
126 | # snapshot: airflow3-moved-to-provider
    |


error[AIR302]: `airflow.kubernetes.secret.K8SModel` is moved into `cncf-kubernetes` provider in Airflow 3.0;
   --> src/mdtest_snippet.py:126:1
    |
126 | K8SModel()
    | ^^^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=7.4.0` and use `K8SModel` from `airflow.providers.cncf.kubernetes.k8s_model` instead.
    |
107 | from airflow.kubernetes.secret import (
    -     K8SModel,
108 |     Secret,
109 | )
110 | from airflow.kubernetes.volume import Volume
111 | from airflow.kubernetes.volume_mount import VolumeMount
112 + from airflow.providers.cncf.kubernetes.k8s_model import K8SModel
113 |
    |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.kubernetes.secret.Secret` is moved into `cncf-kubernetes` provider in Airflow 3.0;
   --> src/mdtest_snippet.py:128:1
    |
128 | Secret()
    | ^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=7.4.0` and use `Secret` from `airflow.providers.cncf.kubernetes.secret` instead.
    |
108 |     K8SModel,
    -     Secret,
109 | )
110 | from airflow.kubernetes.volume import Volume
111 | from airflow.kubernetes.volume_mount import VolumeMount
112 + from airflow.providers.cncf.kubernetes.secret import Secret
113 |
    |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.kubernetes.volume.Volume` is moved into `cncf-kubernetes` provider in Airflow 3.0;
   --> src/mdtest_snippet.py:130:1
    |
130 | Volume()
    | ^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=7.4.0` and use `V1Volume` from `kubernetes.client.models` instead.
    |
112 | from airflow.kubernetes.volume_mount import VolumeMount
113 + from kubernetes.client.models import V1Volume
114 |
--------------------------------------------------------------------------------
130 | # snapshot: airflow3-moved-to-provider
    - Volume()
131 + V1Volume()
132 | # snapshot: airflow3-moved-to-provider
    |


error[AIR302]: `airflow.kubernetes.volume_mount.VolumeMount` is moved into `cncf-kubernetes` provider in Airflow 3.0;
   --> src/mdtest_snippet.py:132:1
    |
132 | VolumeMount()
    | ^^^^^^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=7.4.0` and use `V1VolumeMount` from `kubernetes.client.models` instead.
    |
112 | from airflow.kubernetes.volume_mount import VolumeMount
113 + from kubernetes.client.models import V1VolumeMount
114 |
--------------------------------------------------------------------------------
132 | # snapshot: airflow3-moved-to-provider
    - VolumeMount()
133 + V1VolumeMount()
134 |
    |
```

Additional helper names and the deprecated pod generator alias are reported.

```py
from airflow.kubernetes.kubernetes_helper_functions import (
    annotations_to_key,
    get_logs_task_metadata,
    rand_str,
)

# snapshot: airflow3-moved-to-provider
annotations_to_key()
# snapshot: airflow3-moved-to-provider
get_logs_task_metadata()
# snapshot: airflow3-moved-to-provider
rand_str()

from airflow.kubernetes.pod_generator import PodGeneratorDeprecated

# snapshot: airflow3-moved-to-provider
PodGeneratorDeprecated()

```

```snapshot
error[AIR302]: `airflow.kubernetes.kubernetes_helper_functions.annotations_to_key` is moved into `cncf-kubernetes` provider in Airflow 3.0;
   --> src/mdtest_snippet.py:141:1
    |
141 | annotations_to_key()
    | ^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=7.4.0` and use `annotations_to_key` from `airflow.providers.cncf.kubernetes.kubernetes_helper_functions` instead.
    |
134 | from airflow.kubernetes.kubernetes_helper_functions import (
    -     annotations_to_key,
135 |     get_logs_task_metadata,
136 |     rand_str,
137 | )
138 + from airflow.providers.cncf.kubernetes.kubernetes_helper_functions import annotations_to_key
139 |
    |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.kubernetes.kubernetes_helper_functions.get_logs_task_metadata` is moved into `cncf-kubernetes` provider in Airflow 3.0;
   --> src/mdtest_snippet.py:143:1
    |
143 | get_logs_task_metadata()
    | ^^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=7.4.0` and use `get_logs_task_metadata` from `airflow.providers.cncf.kubernetes.kubernetes_helper_functions` instead.
    |
135 |     annotations_to_key,
    -     get_logs_task_metadata,
136 |     rand_str,
137 | )
138 + from airflow.providers.cncf.kubernetes.kubernetes_helper_functions import get_logs_task_metadata
139 |
    |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.kubernetes.kubernetes_helper_functions.rand_str` is moved into `cncf-kubernetes` provider in Airflow 3.0;
   --> src/mdtest_snippet.py:145:1
    |
145 | rand_str()
    | ^^^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=7.4.0` and use `rand_str` from `airflow.providers.cncf.kubernetes.kubernetes_helper_functions` instead.
    |
136 |     get_logs_task_metadata,
    -     rand_str,
137 | )
138 + from airflow.providers.cncf.kubernetes.kubernetes_helper_functions import rand_str
139 |
    |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.kubernetes.pod_generator.PodGeneratorDeprecated` is moved into `cncf-kubernetes` provider in Airflow 3.0;
   --> src/mdtest_snippet.py:150:1
    |
150 | PodGeneratorDeprecated()
    | ^^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-cncf-kubernetes>=7.4.0` and use `PodGenerator` from `airflow.providers.cncf.kubernetes.pod_generator` instead.
    |
147 | from airflow.kubernetes.pod_generator import PodGeneratorDeprecated
148 + from airflow.providers.cncf.kubernetes.pod_generator import PodGenerator
149 |
    |
note: This is an unsafe fix and may change runtime behavior
```

## MySQL

The MySQL hook and Presto-to-MySQL operators moved to the MySQL provider.

```py
from __future__ import annotations

from airflow.hooks.mysql_hook import MySqlHook
from airflow.operators.presto_to_mysql import (
    PrestoToMySqlOperator,
    PrestoToMySqlTransfer,
)

# snapshot: airflow3-moved-to-provider
MySqlHook()
# snapshot: airflow3-moved-to-provider
PrestoToMySqlOperator()
# snapshot: airflow3-moved-to-provider
PrestoToMySqlTransfer()

```

```snapshot
error[AIR302]: `airflow.hooks.mysql_hook.MySqlHook` is moved into `mysql` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:10:1
   |
10 | MySqlHook()
   | ^^^^^^^^^
help: Install `apache-airflow-providers-mysql>=1.0.0` and use `MySqlHook` from `airflow.providers.mysql.hooks.mysql` instead.
  |
2 |
  - from airflow.hooks.mysql_hook import MySqlHook
3 | from airflow.operators.presto_to_mysql import (
4 |     PrestoToMySqlOperator,
5 |     PrestoToMySqlTransfer,
6 | )
7 + from airflow.providers.mysql.hooks.mysql import MySqlHook
8 |
  |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.presto_to_mysql.PrestoToMySqlOperator` is moved into `mysql` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:12:1
   |
12 | PrestoToMySqlOperator()
   | ^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-mysql>=1.0.0` and use `PrestoToMySqlOperator` from `airflow.providers.mysql.transfers.presto_to_mysql` instead.
  |
4 | from airflow.operators.presto_to_mysql import (
  -     PrestoToMySqlOperator,
5 |     PrestoToMySqlTransfer,
6 | )
7 + from airflow.providers.mysql.transfers.presto_to_mysql import PrestoToMySqlOperator
8 |
  |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.presto_to_mysql.PrestoToMySqlTransfer` is moved into `mysql` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:14:1
   |
14 | PrestoToMySqlTransfer()
   | ^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-mysql>=1.0.0` and use `PrestoToMySqlOperator` from `airflow.providers.mysql.transfers.presto_to_mysql` instead.
  |
4 | from airflow.operators.presto_to_mysql import (
  -     PrestoToMySqlOperator,
5 |     PrestoToMySqlTransfer,
6 | )
7 + from airflow.providers.mysql.transfers.presto_to_mysql import PrestoToMySqlOperator
8 |
  |
note: This is an unsafe fix and may change runtime behavior
```

## Oracle

The Oracle hook moved to its provider.

```py
from __future__ import annotations

from airflow.hooks.oracle_hook import OracleHook

# snapshot: airflow3-moved-to-provider
OracleHook()

```

```snapshot
error[AIR302]: `airflow.hooks.oracle_hook.OracleHook` is moved into `oracle` provider in Airflow 3.0;
 --> src/mdtest_snippet.py:6:1
  |
6 | OracleHook()
  | ^^^^^^^^^^
help: Install `apache-airflow-providers-oracle>=1.0.0` and use `OracleHook` from `airflow.providers.oracle.hooks.oracle` instead.
  |
2 |
  - from airflow.hooks.oracle_hook import OracleHook
3 + from airflow.providers.oracle.hooks.oracle import OracleHook
4 |
  |
note: This is an unsafe fix and may change runtime behavior
```

## Papermill

The Papermill operator moved to its provider.

```py
from __future__ import annotations

from airflow.operators.papermill_operator import PapermillOperator

# snapshot: airflow3-moved-to-provider
PapermillOperator()

```

```snapshot
error[AIR302]: `airflow.operators.papermill_operator.PapermillOperator` is moved into `papermill` provider in Airflow 3.0;
 --> src/mdtest_snippet.py:6:1
  |
6 | PapermillOperator()
  | ^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-papermill>=1.0.0` and use `PapermillOperator` from `airflow.providers.papermill.operators.papermill` instead.
  |
2 |
  - from airflow.operators.papermill_operator import PapermillOperator
3 + from airflow.providers.papermill.operators.papermill import PapermillOperator
4 |
  |
note: This is an unsafe fix and may change runtime behavior
```

## Pig

The Pig hook and operator moved to the Pig provider.

```py
from __future__ import annotations

from airflow.hooks.pig_hook import PigCliHook
from airflow.operators.pig_operator import PigOperator

# snapshot: airflow3-moved-to-provider
PigCliHook()
# snapshot: airflow3-moved-to-provider
PigOperator()

```

```snapshot
error[AIR302]: `airflow.hooks.pig_hook.PigCliHook` is moved into `apache-pig` provider in Airflow 3.0;
 --> src/mdtest_snippet.py:7:1
  |
7 | PigCliHook()
  | ^^^^^^^^^^
help: Install `apache-airflow-providers-apache-pig>=1.0.0` and use `PigCliHook` from `airflow.providers.apache.pig.hooks.pig` instead.
  |
2 |
  - from airflow.hooks.pig_hook import PigCliHook
3 | from airflow.operators.pig_operator import PigOperator
4 + from airflow.providers.apache.pig.hooks.pig import PigCliHook
5 |
  |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.pig_operator.PigOperator` is moved into `apache-pig` provider in Airflow 3.0;
 --> src/mdtest_snippet.py:9:1
  |
9 | PigOperator()
  | ^^^^^^^^^^^
help: Install `apache-airflow-providers-apache-pig>=1.0.0` and use `PigOperator` from `airflow.providers.apache.pig.operators.pig` instead.
  |
3 | from airflow.hooks.pig_hook import PigCliHook
  - from airflow.operators.pig_operator import PigOperator
4 + from airflow.providers.apache.pig.operators.pig import PigOperator
5 |
  |
note: This is an unsafe fix and may change runtime behavior
```

## Postgres

The Postgres hook moved to its provider; the unrelated `Mapping` import is accepted.

```py
from __future__ import annotations

from airflow.hooks.postgres_hook import PostgresHook
from airflow.operators.postgres_operator import Mapping

# snapshot: airflow3-moved-to-provider
PostgresHook()
Mapping()

```

```snapshot
error[AIR302]: `airflow.hooks.postgres_hook.PostgresHook` is moved into `postgres` provider in Airflow 3.0;
 --> src/mdtest_snippet.py:7:1
  |
7 | PostgresHook()
  | ^^^^^^^^^^^^
help: Install `apache-airflow-providers-postgres>=1.0.0` and use `PostgresHook` from `airflow.providers.postgres.hooks.postgres` instead.
  |
2 |
  - from airflow.hooks.postgres_hook import PostgresHook
3 | from airflow.operators.postgres_operator import Mapping
4 + from airflow.providers.postgres.hooks.postgres import PostgresHook
5 |
  |
note: This is an unsafe fix and may change runtime behavior
```

## Presto

The Presto hook moved to its provider.

```py
from __future__ import annotations

from airflow.hooks.presto_hook import PrestoHook

# snapshot: airflow3-moved-to-provider
PrestoHook()

```

```snapshot
error[AIR302]: `airflow.hooks.presto_hook.PrestoHook` is moved into `presto` provider in Airflow 3.0;
 --> src/mdtest_snippet.py:6:1
  |
6 | PrestoHook()
  | ^^^^^^^^^^
help: Install `apache-airflow-providers-presto>=1.0.0` and use `PrestoHook` from `airflow.providers.presto.hooks.presto` instead.
  |
2 |
  - from airflow.hooks.presto_hook import PrestoHook
3 + from airflow.providers.presto.hooks.presto import PrestoHook
4 |
  |
note: This is an unsafe fix and may change runtime behavior
```

## Samba

The Samba hook moved to its provider.

```py
from __future__ import annotations

from airflow.hooks.samba_hook import SambaHook

# snapshot: airflow3-moved-to-provider
SambaHook()

```

```snapshot
error[AIR302]: `airflow.hooks.samba_hook.SambaHook` is moved into `samba` provider in Airflow 3.0;
 --> src/mdtest_snippet.py:6:1
  |
6 | SambaHook()
  | ^^^^^^^^^
help: Install `apache-airflow-providers-samba>=1.0.0` and use `SambaHook` from `airflow.providers.samba.hooks.samba` instead.
  |
2 |
  - from airflow.hooks.samba_hook import SambaHook
3 + from airflow.providers.samba.hooks.samba import SambaHook
4 |
  |
note: This is an unsafe fix and may change runtime behavior
```

## Slack

The Slack hook and API operators moved to the Slack provider.

```py
from __future__ import annotations

from airflow.hooks.slack_hook import SlackHook
from airflow.operators.slack_operator import SlackAPIOperator, SlackAPIPostOperator

# snapshot: airflow3-moved-to-provider
SlackHook()
# snapshot: airflow3-moved-to-provider
SlackAPIOperator()
# snapshot: airflow3-moved-to-provider
SlackAPIPostOperator()

```

```snapshot
error[AIR302]: `airflow.hooks.slack_hook.SlackHook` is moved into `slack` provider in Airflow 3.0;
 --> src/mdtest_snippet.py:7:1
  |
7 | SlackHook()
  | ^^^^^^^^^
help: Install `apache-airflow-providers-slack>=1.0.0` and use `SlackHook` from `airflow.providers.slack.hooks.slack` instead.
  |
2 |
  - from airflow.hooks.slack_hook import SlackHook
3 | from airflow.operators.slack_operator import SlackAPIOperator, SlackAPIPostOperator
4 + from airflow.providers.slack.hooks.slack import SlackHook
5 |
  |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.slack_operator.SlackAPIOperator` is moved into `slack` provider in Airflow 3.0;
 --> src/mdtest_snippet.py:9:1
  |
9 | SlackAPIOperator()
  | ^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-slack>=1.0.0` and use `SlackAPIOperator` from `airflow.providers.slack.operators.slack` instead.
  |
3 | from airflow.hooks.slack_hook import SlackHook
  - from airflow.operators.slack_operator import SlackAPIOperator, SlackAPIPostOperator
4 + from airflow.operators.slack_operator import SlackAPIPostOperator
5 + from airflow.providers.slack.operators.slack import SlackAPIOperator
6 |
  |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.slack_operator.SlackAPIPostOperator` is moved into `slack` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:11:1
   |
11 | SlackAPIPostOperator()
   | ^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-slack>=1.0.0` and use `SlackAPIPostOperator` from `airflow.providers.slack.operators.slack` instead.
  |
3 | from airflow.hooks.slack_hook import SlackHook
  - from airflow.operators.slack_operator import SlackAPIOperator, SlackAPIPostOperator
4 + from airflow.operators.slack_operator import SlackAPIOperator
5 + from airflow.providers.slack.operators.slack import SlackAPIPostOperator
6 |
  |
note: This is an unsafe fix and may change runtime behavior
```

## SMTP

Both legacy email-operator imports moved to the SMTP provider.

```py
from __future__ import annotations

from airflow.operators.email_operator import EmailOperator

# snapshot: airflow3-moved-to-provider
EmailOperator()

from airflow.operators.email import EmailOperator

# snapshot: airflow3-moved-to-provider
EmailOperator()

```

```snapshot
error[AIR302]: `airflow.operators.email_operator.EmailOperator` is moved into `smtp` provider in Airflow 3.0;
 --> src/mdtest_snippet.py:6:1
  |
6 | EmailOperator()
  | ^^^^^^^^^^^^^
help: Install `apache-airflow-providers-smtp>=1.0.0` and use `EmailOperator` from `airflow.providers.smtp.operators.smtp` instead.
  |
2 |
  - from airflow.operators.email_operator import EmailOperator
3 + from airflow.providers.smtp.operators.smtp import EmailOperator
4 |
  |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.email.EmailOperator` is moved into `smtp` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:11:1
   |
11 | EmailOperator()
   | ^^^^^^^^^^^^^
help: Install `apache-airflow-providers-smtp>=1.0.0` and use `EmailOperator` from `airflow.providers.smtp.operators.smtp` instead.
  |
7 |
  - from airflow.operators.email import EmailOperator
8 + from airflow.providers.smtp.operators.smtp import EmailOperator
9 |
  |
note: This is an unsafe fix and may change runtime behavior
```

## SQLite

The SQLite hook moved to its provider.

```py
from __future__ import annotations

from airflow.hooks.sqlite_hook import SqliteHook

# snapshot: airflow3-moved-to-provider
SqliteHook()

```

```snapshot
error[AIR302]: `airflow.hooks.sqlite_hook.SqliteHook` is moved into `sqlite` provider in Airflow 3.0;
 --> src/mdtest_snippet.py:6:1
  |
6 | SqliteHook()
  | ^^^^^^^^^^
help: Install `apache-airflow-providers-sqlite>=1.0.0` and use `SqliteHook` from `airflow.providers.sqlite.hooks.sqlite` instead.
  |
2 |
  - from airflow.hooks.sqlite_hook import SqliteHook
3 + from airflow.providers.sqlite.hooks.sqlite import SqliteHook
4 |
  |
note: This is an unsafe fix and may change runtime behavior
```

## Standard provider

Bash, DAG-run, and latest-only operators moved to the standard provider.

```py
from __future__ import annotations

from airflow.operators.bash_operator import BashOperator
from airflow.operators.dagrun_operator import (
    TriggerDagRunLink,
    TriggerDagRunOperator,
)
from airflow.operators.latest_only_operator import LatestOnlyOperator
from airflow.operators.python_operator import (
    BranchPythonOperator,
    PythonOperator,
    PythonVirtualenvOperator,
    ShortCircuitOperator,
)
from airflow.sensors.external_task_sensor import (
    ExternalTaskMarker,
    ExternalTaskSensor,
)

# snapshot: airflow3-moved-to-provider
BashOperator()

# snapshot: airflow3-moved-to-provider
TriggerDagRunLink()
# snapshot: airflow3-moved-to-provider
TriggerDagRunOperator()

# snapshot: airflow3-moved-to-provider
LatestOnlyOperator()

```

```snapshot
error[AIR302]: `airflow.operators.bash_operator.BashOperator` is moved into `standard` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:21:1
   |
21 | BashOperator()
   | ^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.1` and use `BashOperator` from `airflow.providers.standard.operators.bash` instead.
   |
2  |
   - from airflow.operators.bash_operator import BashOperator
3  | from airflow.operators.dagrun_operator import (
--------------------------------------------------------------------------------
17 | )
18 + from airflow.providers.standard.operators.bash import BashOperator
19 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.dagrun_operator.TriggerDagRunLink` is moved into `standard` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:24:1
   |
24 | TriggerDagRunLink()
   | ^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.2` and use `TriggerDagRunLink` from `airflow.providers.standard.operators.trigger_dagrun` instead.
   |
4  | from airflow.operators.dagrun_operator import (
   -     TriggerDagRunLink,
5  |     TriggerDagRunOperator,
--------------------------------------------------------------------------------
17 | )
18 + from airflow.providers.standard.operators.trigger_dagrun import TriggerDagRunLink
19 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.dagrun_operator.TriggerDagRunOperator` is moved into `standard` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:26:1
   |
26 | TriggerDagRunOperator()
   | ^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.2` and use `TriggerDagRunOperator` from `airflow.providers.standard.operators.trigger_dagrun` instead.
   |
5  |     TriggerDagRunLink,
   -     TriggerDagRunOperator,
6  | )
--------------------------------------------------------------------------------
17 | )
18 + from airflow.providers.standard.operators.trigger_dagrun import TriggerDagRunOperator
19 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.latest_only_operator.LatestOnlyOperator` is moved into `standard` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:29:1
   |
29 | LatestOnlyOperator()
   | ^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.3` and use `LatestOnlyOperator` from `airflow.providers.standard.operators.latest_only` instead.
   |
7  | )
   - from airflow.operators.latest_only_operator import LatestOnlyOperator
8  | from airflow.operators.python_operator import (
--------------------------------------------------------------------------------
17 | )
18 + from airflow.providers.standard.operators.latest_only import LatestOnlyOperator
19 |
   |
note: This is an unsafe fix and may change runtime behavior
```

Python operators and external-task sensors moved to the same provider.

```py
# snapshot: airflow3-moved-to-provider
BranchPythonOperator()
# snapshot: airflow3-moved-to-provider
PythonOperator()
# snapshot: airflow3-moved-to-provider
PythonVirtualenvOperator()
# snapshot: airflow3-moved-to-provider
ShortCircuitOperator()

# snapshot: airflow3-moved-to-provider
ExternalTaskMarker()
# snapshot: airflow3-moved-to-provider
ExternalTaskSensor()


```

```snapshot
error[AIR302]: `airflow.operators.python_operator.BranchPythonOperator` is moved into `standard` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:32:1
   |
32 | BranchPythonOperator()
   | ^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.1` and use `BranchPythonOperator` from `airflow.providers.standard.operators.python` instead.
   |
9  | from airflow.operators.python_operator import (
   -     BranchPythonOperator,
10 |     PythonOperator,
--------------------------------------------------------------------------------
17 | )
18 + from airflow.providers.standard.operators.python import BranchPythonOperator
19 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.python_operator.PythonOperator` is moved into `standard` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:34:1
   |
34 | PythonOperator()
   | ^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.1` and use `PythonOperator` from `airflow.providers.standard.operators.python` instead.
   |
10 |     BranchPythonOperator,
   -     PythonOperator,
11 |     PythonVirtualenvOperator,
--------------------------------------------------------------------------------
17 | )
18 + from airflow.providers.standard.operators.python import PythonOperator
19 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.python_operator.PythonVirtualenvOperator` is moved into `standard` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:36:1
   |
36 | PythonVirtualenvOperator()
   | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.1` and use `PythonVirtualenvOperator` from `airflow.providers.standard.operators.python` instead.
   |
11 |     PythonOperator,
   -     PythonVirtualenvOperator,
12 |     ShortCircuitOperator,
--------------------------------------------------------------------------------
17 | )
18 + from airflow.providers.standard.operators.python import PythonVirtualenvOperator
19 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.python_operator.ShortCircuitOperator` is moved into `standard` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:38:1
   |
38 | ShortCircuitOperator()
   | ^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.1` and use `ShortCircuitOperator` from `airflow.providers.standard.operators.python` instead.
   |
12 |     PythonVirtualenvOperator,
   -     ShortCircuitOperator,
13 | )
--------------------------------------------------------------------------------
17 | )
18 + from airflow.providers.standard.operators.python import ShortCircuitOperator
19 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.sensors.external_task_sensor.ExternalTaskMarker` is moved into `standard` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:41:1
   |
41 | ExternalTaskMarker()
   | ^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.3` and use `ExternalTaskMarker` from `airflow.providers.standard.sensors.external_task` instead.
   |
15 | from airflow.sensors.external_task_sensor import (
   -     ExternalTaskMarker,
16 |     ExternalTaskSensor,
17 | )
18 + from airflow.providers.standard.sensors.external_task import ExternalTaskMarker
19 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.sensors.external_task_sensor.ExternalTaskSensor` is moved into `standard` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:43:1
   |
43 | ExternalTaskSensor()
   | ^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.3` and use `ExternalTaskSensor` from `airflow.providers.standard.sensors.external_task` instead.
   |
16 |     ExternalTaskMarker,
   -     ExternalTaskSensor,
17 | )
18 + from airflow.providers.standard.sensors.external_task import ExternalTaskSensor
19 |
   |
note: This is an unsafe fix and may change runtime behavior
```

Subprocess helpers, trigger links, and the wait sensor have individual replacements.

```py
from airflow.hooks.subprocess import SubprocessResult

# snapshot: airflow3-moved-to-provider
SubprocessResult()

from airflow.hooks.subprocess import working_directory

# snapshot: airflow3-moved-to-provider
working_directory()

from airflow.operators.datetime import target_times_as_dates

# snapshot: airflow3-moved-to-provider
target_times_as_dates()

from airflow.operators.trigger_dagrun import TriggerDagRunLink

# snapshot: airflow3-moved-to-provider
TriggerDagRunLink()

from airflow.sensors.external_task import ExternalTaskSensorLink

# snapshot: airflow3-moved-to-provider
ExternalTaskSensorLink()

from airflow.sensors.time_delta import WaitSensor

# snapshot: airflow3-moved-to-provider
WaitSensor()

```

```snapshot
error[AIR302]: `airflow.hooks.subprocess.SubprocessResult` is moved into `standard` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:49:1
   |
49 | SubprocessResult()
   | ^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.3` and use `SubprocessResult` from `airflow.providers.standard.hooks.subprocess` instead.
   |
45 |
   - from airflow.hooks.subprocess import SubprocessResult
46 + from airflow.providers.standard.hooks.subprocess import SubprocessResult
47 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.hooks.subprocess.working_directory` is moved into `standard` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:54:1
   |
54 | working_directory()
   | ^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.3` and use `working_directory` from `airflow.providers.standard.hooks.subprocess` instead.
   |
50 |
   - from airflow.hooks.subprocess import working_directory
51 + from airflow.providers.standard.hooks.subprocess import working_directory
52 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.datetime.target_times_as_dates` is moved into `standard` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:59:1
   |
59 | target_times_as_dates()
   | ^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.1` and use `target_times_as_dates` from `airflow.providers.standard.operators.datetime` instead.
   |
55 |
   - from airflow.operators.datetime import target_times_as_dates
56 + from airflow.providers.standard.operators.datetime import target_times_as_dates
57 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.trigger_dagrun.TriggerDagRunLink` is moved into `standard` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:64:1
   |
64 | TriggerDagRunLink()
   | ^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.2` and use `TriggerDagRunLink` from `airflow.providers.standard.operators.trigger_dagrun` instead.
   |
60 |
   - from airflow.operators.trigger_dagrun import TriggerDagRunLink
61 + from airflow.providers.standard.operators.trigger_dagrun import TriggerDagRunLink
62 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.sensors.external_task.ExternalTaskSensorLink` is moved into `standard` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:69:1
   |
69 | ExternalTaskSensorLink()
   | ^^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.3` and use `ExternalDagLink` from `airflow.providers.standard.sensors.external_task` instead.
   |
66 | from airflow.sensors.external_task import ExternalTaskSensorLink
67 + from airflow.providers.standard.sensors.external_task import ExternalDagLink
68 |
69 | # snapshot: airflow3-moved-to-provider
   - ExternalTaskSensorLink()
70 + ExternalDagLink()
71 |
   |


error[AIR302]: `airflow.sensors.time_delta.WaitSensor` is moved into `standard` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:74:1
   |
74 | WaitSensor()
   | ^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.1` and use `WaitSensor` from `airflow.providers.standard.sensors.time_delta` instead.
   |
70 |
   - from airflow.sensors.time_delta import WaitSensor
71 + from airflow.providers.standard.sensors.time_delta import WaitSensor
72 |
   |
note: This is an unsafe fix and may change runtime behavior
```

Dummy and empty operator aliases and the older external-task link are mapped too.

```py
from airflow.operators.dummy import DummyOperator

# snapshot: airflow3-moved-to-provider
DummyOperator()

from airflow.operators.dummy import EmptyOperator

# snapshot: airflow3-moved-to-provider
EmptyOperator()

from airflow.operators.dummy_operator import DummyOperator

# snapshot: airflow3-moved-to-provider
DummyOperator()

from airflow.operators.dummy_operator import EmptyOperator

# snapshot: airflow3-moved-to-provider
EmptyOperator()

from airflow.sensors.external_task_sensor import ExternalTaskSensorLink

# snapshot: airflow3-moved-to-provider
ExternalTaskSensorLink()

```

```snapshot
error[AIR302]: `airflow.operators.dummy.DummyOperator` is moved into `standard` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:79:1
   |
79 | DummyOperator()
   | ^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.2` and use `EmptyOperator` from `airflow.providers.standard.operators.empty` instead.
   |
76 | from airflow.operators.dummy import DummyOperator
77 + from airflow.providers.standard.operators.empty import EmptyOperator
78 |
79 | # snapshot: airflow3-moved-to-provider
   - DummyOperator()
80 + EmptyOperator()
81 |
   |


error[AIR302]: `airflow.operators.dummy.EmptyOperator` is moved into `standard` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:84:1
   |
84 | EmptyOperator()
   | ^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.2` and use `EmptyOperator` from `airflow.providers.standard.operators.empty` instead.
   |
80 |
   - from airflow.operators.dummy import EmptyOperator
81 + from airflow.providers.standard.operators.empty import EmptyOperator
82 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.dummy_operator.DummyOperator` is moved into `standard` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:89:1
   |
89 | DummyOperator()
   | ^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.2` and use `EmptyOperator` from `airflow.providers.standard.operators.empty` instead.
   |
86 | from airflow.operators.dummy_operator import DummyOperator
87 + from airflow.providers.standard.operators.empty import EmptyOperator
88 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.operators.dummy_operator.EmptyOperator` is moved into `standard` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:94:1
   |
94 | EmptyOperator()
   | ^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.2` and use `EmptyOperator` from `airflow.providers.standard.operators.empty` instead.
   |
90 |
   - from airflow.operators.dummy_operator import EmptyOperator
91 + from airflow.providers.standard.operators.empty import EmptyOperator
92 |
   |
note: This is an unsafe fix and may change runtime behavior


error[AIR302]: `airflow.sensors.external_task_sensor.ExternalTaskSensorLink` is moved into `standard` provider in Airflow 3.0;
  --> src/mdtest_snippet.py:99:1
   |
99 | ExternalTaskSensorLink()
   | ^^^^^^^^^^^^^^^^^^^^^^
help: Install `apache-airflow-providers-standard>=0.0.3` and use `ExternalDagLink` from `airflow.providers.standard.sensors.external_task` instead.
    |
96  | from airflow.sensors.external_task_sensor import ExternalTaskSensorLink
97  + from airflow.providers.standard.sensors.external_task import ExternalDagLink
98  |
99  | # snapshot: airflow3-moved-to-provider
    - ExternalTaskSensorLink()
100 + ExternalDagLink()
    |
```

## Zendesk

The Zendesk hook moved to its provider.

```py
from __future__ import annotations

from airflow.hooks.zendesk_hook import ZendeskHook

# snapshot: airflow3-moved-to-provider
ZendeskHook()

```

```snapshot
error[AIR302]: `airflow.hooks.zendesk_hook.ZendeskHook` is moved into `zendesk` provider in Airflow 3.0;
 --> src/mdtest_snippet.py:6:1
  |
6 | ZendeskHook()
  | ^^^^^^^^^^^
help: Install `apache-airflow-providers-zendesk>=1.0.0` and use `ZendeskHook` from `airflow.providers.zendesk.hooks.zendesk` instead.
  |
2 |
  - from airflow.hooks.zendesk_hook import ZendeskHook
3 + from airflow.providers.zendesk.hooks.zendesk import ZendeskHook
4 |
  |
note: This is an unsafe fix and may change runtime behavior
```

## Compatibility import

A fallback import that supports the provider and legacy locations is accepted.

```py
from __future__ import annotations

try:
    from airflow.providers.http.operators.http import HttpOperator
except ModuleNotFoundError:
    from airflow.operators.http_operator import SimpleHttpOperator as HttpOperator

HttpOperator()

```
