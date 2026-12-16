# `snmp-insecure-version` (`S508`)

```toml
target-version = "py315"
lint.select = ["S508"]
```

## SNMP versions

SNMPv1 and SNMPv2 community models are reported; model 2 is accepted.

```py
from pysnmp.hlapi import CommunityData

# snapshot: snmp-insecure-version
CommunityData("public", mpModel=0)
# error: [snmp-insecure-version] "The use of SNMPv1 and SNMPv2 is insecure. Use SNMPv3 if able."
CommunityData("public", mpModel=1)

CommunityData("public", mpModel=2)  # OK
```

```snapshot
error[S508]: The use of SNMPv1 and SNMPv2 is insecure. Use SNMPv3 if able.
 --> src/mdtest_snippet.py:4:25
  |
4 | CommunityData("public", mpModel=0)
  |                         ^^^^^^^^^
```

The same check applies to the supported synchronous and asyncio API paths.

```py
import pysnmp.hlapi.asyncio
import pysnmp.hlapi.v1arch
import pysnmp.hlapi.v1arch.asyncio
import pysnmp.hlapi.v1arch.asyncio.auth
import pysnmp.hlapi.v3arch
import pysnmp.hlapi.v3arch.asyncio
import pysnmp.hlapi.v3arch.asyncio.auth
import pysnmp.hlapi.auth

# error: [snmp-insecure-version] "The use of SNMPv1 and SNMPv2 is insecure. Use SNMPv3 if able."
pysnmp.hlapi.asyncio.CommunityData("public", mpModel=0)
# error: [snmp-insecure-version] "The use of SNMPv1 and SNMPv2 is insecure. Use SNMPv3 if able."
pysnmp.hlapi.v1arch.asyncio.auth.CommunityData("public", mpModel=0)
# error: [snmp-insecure-version] "The use of SNMPv1 and SNMPv2 is insecure. Use SNMPv3 if able."
pysnmp.hlapi.v1arch.asyncio.CommunityData("public", mpModel=0)
# error: [snmp-insecure-version] "The use of SNMPv1 and SNMPv2 is insecure. Use SNMPv3 if able."
pysnmp.hlapi.v1arch.CommunityData("public", mpModel=0)
# error: [snmp-insecure-version] "The use of SNMPv1 and SNMPv2 is insecure. Use SNMPv3 if able."
pysnmp.hlapi.v3arch.asyncio.auth.CommunityData("public", mpModel=0)
# error: [snmp-insecure-version] "The use of SNMPv1 and SNMPv2 is insecure. Use SNMPv3 if able."
pysnmp.hlapi.v3arch.asyncio.CommunityData("public", mpModel=0)
# error: [snmp-insecure-version] "The use of SNMPv1 and SNMPv2 is insecure. Use SNMPv3 if able."
pysnmp.hlapi.v3arch.CommunityData("public", mpModel=0)
# error: [snmp-insecure-version] "The use of SNMPv1 and SNMPv2 is insecure. Use SNMPv3 if able."
pysnmp.hlapi.auth.CommunityData("public", mpModel=0)
```

Those API paths also accept model 2.

```py
pysnmp.hlapi.asyncio.CommunityData("public", mpModel=2)  # OK
pysnmp.hlapi.v1arch.asyncio.auth.CommunityData("public", mpModel=2)  # OK
pysnmp.hlapi.v1arch.asyncio.CommunityData("public", mpModel=2)  # OK
pysnmp.hlapi.v1arch.CommunityData("public", mpModel=2)  # OK
pysnmp.hlapi.v3arch.asyncio.auth.CommunityData("public", mpModel=2)  # OK
pysnmp.hlapi.v3arch.asyncio.CommunityData("public", mpModel=2)  # OK
pysnmp.hlapi.v3arch.CommunityData("public", mpModel=2)  # OK
pysnmp.hlapi.auth.CommunityData("public", mpModel=2)  # OK
```
