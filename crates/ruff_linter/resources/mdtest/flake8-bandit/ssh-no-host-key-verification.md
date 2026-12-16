# `ssh-no-host-key-verification` (`S507`)

```toml
target-version = "py315"
lint.select = ["S507"]
```

## SSH host key policies

Unrelated, omitted, or unknown policies are accepted on recognized SSH clients.

```py
import paramiko
from paramiko import client
from paramiko.client import AutoAddPolicy, WarningPolicy

ssh_client = client.SSHClient()
ssh_client_from_paramiko = paramiko.SSHClient()

ssh_client.set_missing_host_key_policy(policy=foo)
ssh_client.set_missing_host_key_policy(client.MissingHostKeyPolicy)
ssh_client.set_missing_host_key_policy()
ssh_client.set_missing_host_key_policy(foo)
```

Automatically accepting or warning about unknown host keys is reported. The policy can be a class,
an instance, or a keyword argument.

```py
# snapshot: ssh-no-host-key-verification
ssh_client.set_missing_host_key_policy(client.AutoAddPolicy)
# error: [ssh-no-host-key-verification] "Paramiko call with policy set to automatically trust the unknown host key"
ssh_client.set_missing_host_key_policy(client.WarningPolicy)
# snapshot: ssh-no-host-key-verification
ssh_client.set_missing_host_key_policy(client.AutoAddPolicy())
# snapshot: ssh-no-host-key-verification
ssh_client.set_missing_host_key_policy(AutoAddPolicy)
# snapshot: ssh-no-host-key-verification
ssh_client.set_missing_host_key_policy(policy=client.AutoAddPolicy)
# error: [ssh-no-host-key-verification] "Paramiko call with policy set to automatically trust the unknown host key"
ssh_client.set_missing_host_key_policy(policy=client.WarningPolicy)
# error: [ssh-no-host-key-verification] "Paramiko call with policy set to automatically trust the unknown host key"
ssh_client.set_missing_host_key_policy(policy=WarningPolicy)
# snapshot: ssh-no-host-key-verification
ssh_client_from_paramiko.set_missing_host_key_policy(paramiko.AutoAddPolicy)
```

```snapshot
error[S507]: Paramiko call with policy set to automatically trust the unknown host key
  --> src/mdtest_snippet.py:13:40
   |
13 | ssh_client.set_missing_host_key_policy(client.AutoAddPolicy)
   |                                        ^^^^^^^^^^^^^^^^^^^^


error[S507]: Paramiko call with policy set to automatically trust the unknown host key
  --> src/mdtest_snippet.py:17:40
   |
17 | ssh_client.set_missing_host_key_policy(client.AutoAddPolicy())
   |                                        ^^^^^^^^^^^^^^^^^^^^^^


error[S507]: Paramiko call with policy set to automatically trust the unknown host key
  --> src/mdtest_snippet.py:19:40
   |
19 | ssh_client.set_missing_host_key_policy(AutoAddPolicy)
   |                                        ^^^^^^^^^^^^^


error[S507]: Paramiko call with policy set to automatically trust the unknown host key
  --> src/mdtest_snippet.py:21:47
   |
21 | ssh_client.set_missing_host_key_policy(policy=client.AutoAddPolicy)
   |                                               ^^^^^^^^^^^^^^^^^^^^


error[S507]: Paramiko call with policy set to automatically trust the unknown host key
  --> src/mdtest_snippet.py:27:54
   |
27 | ssh_client_from_paramiko.set_missing_host_key_policy(paramiko.AutoAddPolicy)
   |                                                      ^^^^^^^^^^^^^^^^^^^^^^
```

Unrelated receivers and a rebound client name are accepted.

```py
set_missing_host_key_policy(client.AutoAddPolicy)
foo.set_missing_host_key_policy(client.AutoAddPolicy)
ssh_client = 1
ssh_client.set_missing_host_key_policy(client.AutoAddPolicy)
```
