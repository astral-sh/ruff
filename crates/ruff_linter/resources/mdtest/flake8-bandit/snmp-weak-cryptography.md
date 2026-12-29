# `snmp-weak-cryptography` (`S509`)

```toml
target-version = "py315"
lint.select = ["S509"]
```

## SNMP authentication

An SNMPv3 user without both authentication and privacy credentials is reported. Supplying both is
accepted.

```py
from pysnmp.hlapi import UsmUserData


# snapshot: snmp-weak-cryptography
insecure = UsmUserData("securityName")
# error: [snmp-weak-cryptography] "You should not use SNMPv3 without encryption. `noAuthNoPriv` & `authNoPriv` is insecure."
auth_no_priv = UsmUserData("securityName", "authName")

less_insecure = UsmUserData("securityName", "authName", "privName")  # OK
```

```snapshot
error[S509]: You should not use SNMPv3 without encryption. `noAuthNoPriv` & `authNoPriv` is insecure.
 --> src/mdtest_snippet.py:5:12
  |
5 | insecure = UsmUserData("securityName")
  |            ^^^^^^^^^^^
```

The supported asynchronous and qualified API paths are checked too.

```py
import pysnmp.hlapi.asyncio
import pysnmp.hlapi.v3arch.asyncio
import pysnmp.hlapi.v3arch.asyncio.auth
import pysnmp.hlapi.auth

# snapshot: snmp-weak-cryptography
pysnmp.hlapi.asyncio.UsmUserData("user")
# error: [snmp-weak-cryptography] "You should not use SNMPv3 without encryption. `noAuthNoPriv` & `authNoPriv` is insecure."
pysnmp.hlapi.v3arch.asyncio.UsmUserData("user")
# error: [snmp-weak-cryptography] "You should not use SNMPv3 without encryption. `noAuthNoPriv` & `authNoPriv` is insecure."
pysnmp.hlapi.v3arch.asyncio.auth.UsmUserData("user")
# error: [snmp-weak-cryptography] "You should not use SNMPv3 without encryption. `noAuthNoPriv` & `authNoPriv` is insecure."
pysnmp.hlapi.auth.UsmUserData("user")
```

```snapshot
error[S509]: You should not use SNMPv3 without encryption. `noAuthNoPriv` & `authNoPriv` is insecure.
  --> src/mdtest_snippet.py:16:1
   |
16 | pysnmp.hlapi.asyncio.UsmUserData("user")
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Supplying authentication and privacy credentials through those paths is accepted.

```py
pysnmp.hlapi.asyncio.UsmUserData("user", "authkey", "privkey")  # OK
pysnmp.hlapi.v3arch.asyncio.UsmUserData("user", "authkey", "privkey")  # OK
pysnmp.hlapi.v3arch.asyncio.auth.UsmUserData("user", "authkey", "privkey")  # OK
pysnmp.hlapi.auth.UsmUserData("user", "authkey", "privkey")  # OK
```
