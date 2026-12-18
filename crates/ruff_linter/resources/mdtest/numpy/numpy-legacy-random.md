# `numpy-legacy-random` (`NPY002`)

```toml
target-version = "py315"
lint.select = ["NPY002"]
```

## Legacy random functions

Creating a generator with `default_rng` and calling its methods is accepted.

```py
from numpy.random import default_rng

rng = default_rng()
vals = rng.standard_normal(10)
more_vals = rng.standard_normal(10)
numbers = rng.integers(high, size=5)
```

Calling legacy functions through the imported `numpy.random` module is reported. Its `integers` method is not one of the legacy functions checked here.

```py
from numpy import random

# snapshot: numpy-legacy-random
vals = random.standard_normal(10)
# error: [numpy-legacy-random] "Replace legacy `np.random.standard_normal` call with `np.random.Generator`"
more_vals = random.standard_normal(10)
numbers = random.integers(high, size=5)
```

```snapshot
error[NPY002]: Replace legacy `np.random.standard_normal` call with `np.random.Generator`
  --> src/mdtest_snippet.py:10:8
   |
10 | vals = random.standard_normal(10)
   |        ^^^^^^^^^^^^^^^^^^^^^^
```

The fully qualified legacy state-management functions are reported as well.

```py
import numpy

# snapshot: numpy-legacy-random
numpy.random.seed()
# error: [numpy-legacy-random] "Replace legacy `np.random.get_state` call with `np.random.Generator`"
numpy.random.get_state()
# error: [numpy-legacy-random] "Replace legacy `np.random.set_state` call with `np.random.Generator`"
numpy.random.set_state()
```

```snapshot
error[NPY002]: Replace legacy `np.random.seed` call with `np.random.Generator`
  --> src/mdtest_snippet.py:17:1
   |
17 | numpy.random.seed()
   | ^^^^^^^^^^^^^^^^^
```

Legacy sampling, selection, and shuffling functions use the same diagnostic template.

```py
# error: [numpy-legacy-random] "Replace legacy `np.random.rand` call with `np.random.Generator`"
numpy.random.rand()
# error: [numpy-legacy-random] "Replace legacy `np.random.ranf` call with `np.random.Generator`"
numpy.random.ranf()
# error: [numpy-legacy-random] "Replace legacy `np.random.sample` call with `np.random.Generator`"
numpy.random.sample()
# error: [numpy-legacy-random] "Replace legacy `np.random.randn` call with `np.random.Generator`"
numpy.random.randn()
# error: [numpy-legacy-random] "Replace legacy `np.random.randint` call with `np.random.Generator`"
numpy.random.randint()
# error: [numpy-legacy-random] "Replace legacy `np.random.random` call with `np.random.Generator`"
numpy.random.random()
# error: [numpy-legacy-random] "Replace legacy `np.random.random_integers` call with `np.random.Generator`"
numpy.random.random_integers()
# error: [numpy-legacy-random] "Replace legacy `np.random.random_sample` call with `np.random.Generator`"
numpy.random.random_sample()
# error: [numpy-legacy-random] "Replace legacy `np.random.choice` call with `np.random.Generator`"
numpy.random.choice()
# error: [numpy-legacy-random] "Replace legacy `np.random.bytes` call with `np.random.Generator`"
numpy.random.bytes()
# error: [numpy-legacy-random] "Replace legacy `np.random.shuffle` call with `np.random.Generator`"
numpy.random.shuffle()
# error: [numpy-legacy-random] "Replace legacy `np.random.permutation` call with `np.random.Generator`"
numpy.random.permutation()
```

The check includes these distribution samplers.

```py
# error: [numpy-legacy-random] "Replace legacy `np.random.beta` call with `np.random.Generator`"
numpy.random.beta()
# error: [numpy-legacy-random] "Replace legacy `np.random.binomial` call with `np.random.Generator`"
numpy.random.binomial()
# error: [numpy-legacy-random] "Replace legacy `np.random.chisquare` call with `np.random.Generator`"
numpy.random.chisquare()
# error: [numpy-legacy-random] "Replace legacy `np.random.dirichlet` call with `np.random.Generator`"
numpy.random.dirichlet()
# error: [numpy-legacy-random] "Replace legacy `np.random.exponential` call with `np.random.Generator`"
numpy.random.exponential()
# error: [numpy-legacy-random] "Replace legacy `np.random.f` call with `np.random.Generator`"
numpy.random.f()
# error: [numpy-legacy-random] "Replace legacy `np.random.gamma` call with `np.random.Generator`"
numpy.random.gamma()
# error: [numpy-legacy-random] "Replace legacy `np.random.geometric` call with `np.random.Generator`"
numpy.random.geometric()
# error: [numpy-legacy-random] "Replace legacy `np.random.gumbel` call with `np.random.Generator`"
numpy.random.gumbel()
# error: [numpy-legacy-random] "Replace legacy `np.random.hypergeometric` call with `np.random.Generator`"
numpy.random.hypergeometric()
# error: [numpy-legacy-random] "Replace legacy `np.random.laplace` call with `np.random.Generator`"
numpy.random.laplace()
# error: [numpy-legacy-random] "Replace legacy `np.random.logistic` call with `np.random.Generator`"
numpy.random.logistic()
# error: [numpy-legacy-random] "Replace legacy `np.random.lognormal` call with `np.random.Generator`"
numpy.random.lognormal()
# error: [numpy-legacy-random] "Replace legacy `np.random.logseries` call with `np.random.Generator`"
numpy.random.logseries()
# error: [numpy-legacy-random] "Replace legacy `np.random.multinomial` call with `np.random.Generator`"
numpy.random.multinomial()
# error: [numpy-legacy-random] "Replace legacy `np.random.multivariate_normal` call with `np.random.Generator`"
numpy.random.multivariate_normal()
# error: [numpy-legacy-random] "Replace legacy `np.random.negative_binomial` call with `np.random.Generator`"
numpy.random.negative_binomial()
```

The remaining distribution samplers are recognized too.

```py
# error: [numpy-legacy-random] "Replace legacy `np.random.noncentral_chisquare` call with `np.random.Generator`"
numpy.random.noncentral_chisquare()
# error: [numpy-legacy-random] "Replace legacy `np.random.noncentral_f` call with `np.random.Generator`"
numpy.random.noncentral_f()
# error: [numpy-legacy-random] "Replace legacy `np.random.normal` call with `np.random.Generator`"
numpy.random.normal()
# error: [numpy-legacy-random] "Replace legacy `np.random.pareto` call with `np.random.Generator`"
numpy.random.pareto()
# error: [numpy-legacy-random] "Replace legacy `np.random.poisson` call with `np.random.Generator`"
numpy.random.poisson()
# error: [numpy-legacy-random] "Replace legacy `np.random.power` call with `np.random.Generator`"
numpy.random.power()
# error: [numpy-legacy-random] "Replace legacy `np.random.rayleigh` call with `np.random.Generator`"
numpy.random.rayleigh()
# error: [numpy-legacy-random] "Replace legacy `np.random.standard_cauchy` call with `np.random.Generator`"
numpy.random.standard_cauchy()
# error: [numpy-legacy-random] "Replace legacy `np.random.standard_exponential` call with `np.random.Generator`"
numpy.random.standard_exponential()
# error: [numpy-legacy-random] "Replace legacy `np.random.standard_gamma` call with `np.random.Generator`"
numpy.random.standard_gamma()
# error: [numpy-legacy-random] "Replace legacy `np.random.standard_normal` call with `np.random.Generator`"
numpy.random.standard_normal()
# error: [numpy-legacy-random] "Replace legacy `np.random.standard_t` call with `np.random.Generator`"
numpy.random.standard_t()
# error: [numpy-legacy-random] "Replace legacy `np.random.triangular` call with `np.random.Generator`"
numpy.random.triangular()
# error: [numpy-legacy-random] "Replace legacy `np.random.uniform` call with `np.random.Generator`"
numpy.random.uniform()
# error: [numpy-legacy-random] "Replace legacy `np.random.vonmises` call with `np.random.Generator`"
numpy.random.vonmises()
# error: [numpy-legacy-random] "Replace legacy `np.random.wald` call with `np.random.Generator`"
numpy.random.wald()
# error: [numpy-legacy-random] "Replace legacy `np.random.weibull` call with `np.random.Generator`"
numpy.random.weibull()
# error: [numpy-legacy-random] "Replace legacy `np.random.zipf` call with `np.random.Generator`"
numpy.random.zipf()

```
