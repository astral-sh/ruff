# `weak-cryptographic-key` (`S505`)

```toml
target-version = "py315"
lint.select = ["S505"]
```

## Key strength

Adequate DSA, RSA, and elliptic-curve key sizes are accepted across the supported cryptography
libraries.

```py
from cryptography.hazmat import backends
from cryptography.hazmat.primitives.asymmetric import dsa
from cryptography.hazmat.primitives.asymmetric import ec
from cryptography.hazmat.primitives.asymmetric import rsa
from Crypto.PublicKey import DSA as pycrypto_dsa
from Crypto.PublicKey import RSA as pycrypto_rsa
from Cryptodome.PublicKey import DSA as pycryptodomex_dsa
from Cryptodome.PublicKey import RSA as pycryptodomex_rsa

dsa.generate_private_key(key_size=2048, backend=backends.default_backend())
ec.generate_private_key(curve=ec.SECP384R1, backend=backends.default_backend())
rsa.generate_private_key(
    public_exponent=65537, key_size=2048, backend=backends.default_backend()
)
pycrypto_dsa.generate(bits=2048)
pycrypto_rsa.generate(bits=2048)
pycryptodomex_dsa.generate(bits=2048)
pycryptodomex_rsa.generate(bits=2048)
dsa.generate_private_key(2048, backends.default_backend())
ec.generate_private_key(ec.SECP256K1, backends.default_backend())
rsa.generate_private_key(3, 2048, backends.default_backend())
pycrypto_dsa.generate(2048)
pycrypto_rsa.generate(2048)
pycryptodomex_dsa.generate(2048)
pycryptodomex_rsa.generate(2048)
```

Keys below the DSA/RSA or elliptic-curve thresholds are reported, whether the size is positional or
a keyword argument.

```py
# snapshot: weak-cryptographic-key
dsa.generate_private_key(key_size=2047, backend=backends.default_backend())
# snapshot: weak-cryptographic-key
ec.generate_private_key(curve=ec.SECT163R2, backend=backends.default_backend())
rsa.generate_private_key(
    public_exponent=65537,
    # snapshot: weak-cryptographic-key
    key_size=2047,
    backend=backends.default_backend(),
)
# error: [weak-cryptographic-key] "DSA key sizes below 2048 bits are considered breakable"
pycrypto_dsa.generate(bits=2047)
# error: [weak-cryptographic-key] "DSA key sizes below 2048 bits are considered breakable"
pycrypto_rsa.generate(bits=2047)
# error: [weak-cryptographic-key] "DSA key sizes below 2048 bits are considered breakable"
pycryptodomex_dsa.generate(bits=2047)
# error: [weak-cryptographic-key] "DSA key sizes below 2048 bits are considered breakable"
pycryptodomex_rsa.generate(bits=2047)
# snapshot: weak-cryptographic-key
dsa.generate_private_key(2047, backends.default_backend())
# error: [weak-cryptographic-key] "EC key sizes below 224 bits are considered breakable"
ec.generate_private_key(ec.SECT163R2, backends.default_backend())
# error: [weak-cryptographic-key] "RSA key sizes below 2048 bits are considered breakable"
rsa.generate_private_key(3, 2047, backends.default_backend())
# error: [weak-cryptographic-key] "DSA key sizes below 2048 bits are considered breakable"
pycrypto_dsa.generate(2047)
# error: [weak-cryptographic-key] "DSA key sizes below 2048 bits are considered breakable"
pycrypto_rsa.generate(2047)
# error: [weak-cryptographic-key] "DSA key sizes below 2048 bits are considered breakable"
pycryptodomex_dsa.generate(2047)
# error: [weak-cryptographic-key] "DSA key sizes below 2048 bits are considered breakable"
pycryptodomex_rsa.generate(2047)
```

```snapshot
error[S505]: DSA key sizes below 2048 bits are considered breakable
  --> src/mdtest_snippet.py:27:35
   |
27 | dsa.generate_private_key(key_size=2047, backend=backends.default_backend())
   |                                   ^^^^


error[S505]: EC key sizes below 224 bits are considered breakable
  --> src/mdtest_snippet.py:29:31
   |
29 | ec.generate_private_key(curve=ec.SECT163R2, backend=backends.default_backend())
   |                               ^^^^^^^^^^^^


error[S505]: RSA key sizes below 2048 bits are considered breakable
  --> src/mdtest_snippet.py:33:14
   |
33 |     key_size=2047,
   |              ^^^^


error[S505]: DSA key sizes below 2048 bits are considered breakable
  --> src/mdtest_snippet.py:45:26
   |
45 | dsa.generate_private_key(2047, backends.default_backend())
   |                          ^^^^
```

An unknown size or dynamically selected curve cannot be evaluated reliably and is accepted.

```py
rsa.generate_private_key(
    public_exponent=65537, key_size=some_key_size, backend=backends.default_backend()
)

# Can't reliably know which curve was passed, in some cases like below.
ec.generate_private_key(
    curve=curves[self.curve]["create"](self.size), backend=backends.default_backend()
)
```
