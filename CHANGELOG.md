# Changelog

## 0.17.8

Released on 2026-12-17.

### Preview features

- Update categories of 224 rules ([#31689](https://github.com/astral-sh/ruff/pull/31689), [#31690](https://github.com/astral-sh/ruff/pull/31690), [#31694](https://github.com/astral-sh/ruff/pull/31694), [#31695](https://github.com/astral-sh/ruff/pull/31695), [#31697](https://github.com/astral-sh/ruff/pull/31697), [#31698](https://github.com/astral-sh/ruff/pull/31698), [#31700](https://github.com/astral-sh/ruff/pull/31700), [#31701](https://github.com/astral-sh/ruff/pull/31701), [#31734](https://github.com/astral-sh/ruff/pull/31734), [#31735](https://github.com/astral-sh/ruff/pull/31735), [#31756](https://github.com/astral-sh/ruff/pull/31756), [#31758](https://github.com/astral-sh/ruff/pull/31758), [#31760](https://github.com/astral-sh/ruff/pull/31760), [#31831](https://github.com/astral-sh/ruff/pull/31831), [#31832](https://github.com/astral-sh/ruff/pull/31832), [#31839](https://github.com/astral-sh/ruff/pull/31839), [#31894](https://github.com/astral-sh/ruff/pull/31894), [#31897](https://github.com/astral-sh/ruff/pull/31897))

    The following rules are now enabled by default:

    <details markdown="1">
    <summary>Rules</summary>

    - `not-in-test` (`E713`)
    - `not-is-test` (`E714`)
    - `unexpected-special-method-signature` (`PLE0302`)
    - `unspecified-encoding` (`PLW1514`) for targets before Python 3.15
    - `pytest-extraneous-scope-function` (`PT003`)
    - `path-constructor-current-directory` (`PTH201`)
    - `unclear-boolean-precedence` (`RUF021`)
    - `noqa-comments` (`RUF105`)
    - `rule-codes-in-selectors` (`RUF201`)
    - `suspicious-mktemp-usage` (`S306`)
    - `suspicious-unverified-context-usage` (`S323`)
    - `suspicious-telnetlib-import` (`S401`)
    - `request-with-no-cert-validation` (`S501`)
    - `ssl-insecure-version` (`S502`)
    - `ssl-with-bad-defaults` (`S503`)
    - `ssl-with-no-version` (`S504`)
    - `weak-cryptographic-key` (`S505`)
    - `unsafe-yaml-load` (`S506`)
    - `ssh-no-host-key-verification` (`S507`)
    - `snmp-insecure-version` (`S508`)
    - `snmp-weak-cryptography` (`S509`)
    - `dict-get-with-none-default` (`SIM910`)
    - `functional-typed-dict` (`UP013`)
    - `redundant-open-modes` (`UP015`)

    </details>

    The following rules are no longer enabled by default:

    <details markdown="1">
    <summary>Rules</summary>

    - `django-model-without-dunder-str` (`DJ008`)
    - `pandas-use-of-dot-is-null` (`PD003`)
    - `pandas-use-of-dot-not-null` (`PD004`)
    - `useless-import-alias` (`PLC0414`)
    - `pytest-parameter-with-default-value` (`PT028`)
    - `float-equality-comparison` (`RUF069`)
    - `in-dict-keys` (`SIM118`)
    - `unnecessary-class-parentheses` (`UP039`)

    </details>

    The `security` category has been removed. The full list of category changes is shown below:

    <details markdown="1">
    <summary>Rule category changes</summary>

    | Code       | Rule                                                | Old category  | New category  |
    | ---------- | --------------------------------------------------- | ------------- | ------------- |
    | `ANN001`   | `unannotated-parameter`                             | `pedantic`    | `restriction` |
    | `ANN002`   | `unannotated-args`                                  | `pedantic`    | `restriction` |
    | `ANN003`   | `unannotated-kwargs`                                | `pedantic`    | `restriction` |
    | `ANN201`   | `missing-return-annotation-for-public-function`     | `pedantic`    | `restriction` |
    | `ANN202`   | `missing-return-annotation-for-private-function`    | `pedantic`    | `restriction` |
    | `ANN204`   | `missing-return-annotation-for-special-method`      | `pedantic`    | `restriction` |
    | `ANN205`   | `missing-return-annotation-for-static-method`       | `pedantic`    | `restriction` |
    | `ANN206`   | `missing-return-annotation-for-class-method`        | `pedantic`    | `restriction` |
    | `ASYNC116` | `long-sleep-not-forever`                            | `style`       | `suspicious`  |
    | `C403`     | `unnecessary-list-comprehension-set`                | `complexity`  | `performance` |
    | `C404`     | `unnecessary-list-comprehension-dict`               | `complexity`  | `performance` |
    | `C411`     | `unnecessary-list-call`                             | `complexity`  | `performance` |
    | `C413`     | `unnecessary-list-call-around-sorted`               | `complexity`  | `performance` |
    | `C414`     | `unnecessary-double-cast-or-process`                | `complexity`  | `performance` |
    | `C415`     | `unnecessary-subscript-reversal`                    | `complexity`  | `performance` |
    | `C418`     | `unnecessary-literal-within-dict-call`              | `complexity`  | `performance` |
    | `C419`     | `unnecessary-comprehension-in-any-or-all`           | `complexity`  | `performance` |
    | `CPY001`   | `missing-copyright-notice`                          | `pedantic`    | `restriction` |
    | `D100`     | `undocumented-public-module`                        | `pedantic`    | `restriction` |
    | `D101`     | `undocumented-public-class`                         | `pedantic`    | `restriction` |
    | `D102`     | `undocumented-public-method`                        | `pedantic`    | `restriction` |
    | `D103`     | `undocumented-public-function`                      | `pedantic`    | `restriction` |
    | `D104`     | `undocumented-public-package`                       | `pedantic`    | `restriction` |
    | `D105`     | `undocumented-magic-method`                         | `pedantic`    | `restriction` |
    | `D106`     | `undocumented-public-nested-class`                  | `pedantic`    | `restriction` |
    | `D107`     | `undocumented-public-init`                          | `pedantic`    | `restriction` |
    | `D200`     | `unnecessary-multiline-docstring`                   | `pedantic`    | `formatting`  |
    | `D205`     | `incorrect-blank-line-after-docstring-summary`      | `pedantic`    | `formatting`  |
    | `D209`     | `missing-newline-after-last-docstring-paragraph`    | `pedantic`    | `formatting`  |
    | `D212`     | `multiline-docstring-summary-on-separate-line`      | `pedantic`    | `formatting`  |
    | `D213`     | `multiline-docstring-summary-on-first-line`         | `pedantic`    | `formatting`  |
    | `D400`     | `docstring-summary-without-period`                  | `pedantic`    | `restriction` |
    | `D401`     | `non-imperative-docstring-summary`                  | `pedantic`    | `restriction` |
    | `D403`     | `docstring-starts-with-lowercase-letter`            | `pedantic`    | `restriction` |
    | `D404`     | `docstring-starts-with-this`                        | `pedantic`    | `restriction` |
    | `D405`     | `incorrectly-capitalized-docstring-section-name`    | `pedantic`    | `restriction` |
    | `D412`     | `extra-blank-line-before-docstring-section-content` | `pedantic`    | `formatting`  |
    | `D413`     | `missing-blank-line-after-last-docstring-section`   | `pedantic`    | `formatting`  |
    | `D415`     | `docstring-summary-without-terminal-punctuation`    | `pedantic`    | `restriction` |
    | `D418`     | `overload-with-docstring`                           | `pedantic`    | `restriction` |
    | `D420`     | `incorrect-docstring-section-order`                 | `pedantic`    | `restriction` |
    | `D421`     | `property-docstring-starts-with-verb`               | `pedantic`    | `restriction` |
    | `DJ003`    | `django-locals-in-render-function`                  | `security`    | `pedantic`    |
    | `DJ006`    | `django-exclude-with-model-form`                    | `security`    | `pedantic`    |
    | `DJ007`    | `django-all-with-model-form`                        | `security`    | `pedantic`    |
    | `DJ008`    | `django-model-without-dunder-str`                   | `style`       | `pedantic`    |
    | `DOC201`   | `missing-docstring-returns-section`                 | `pedantic`    | `restriction` |
    | `DOC402`   | `missing-docstring-yields-section`                  | `pedantic`    | `restriction` |
    | `DOC501`   | `undocumented-raised-exception`                     | `pedantic`    | `restriction` |
    | `DTZ001`   | `call-datetime-without-tzinfo`                      | `pedantic`    | `restriction` |
    | `DTZ005`   | `call-datetime-now-without-tzinfo`                  | `pedantic`    | `restriction` |
    | `DTZ006`   | `call-datetime-fromtimestamp`                       | `pedantic`    | `restriction` |
    | `DTZ007`   | `call-datetime-strptime-without-zone`               | `pedantic`    | `restriction` |
    | `DTZ011`   | `call-date-today`                                   | `pedantic`    | `restriction` |
    | `DTZ012`   | `call-date-fromtimestamp`                           | `pedantic`    | `restriction` |
    | `DTZ901`   | `datetime-min-max`                                  | `pedantic`    | `restriction` |
    | `E266`     | `multiple-leading-hashes-for-block-comment`         | `pedantic`    | `formatting`  |
    | `E713`     | `not-in-test`                                       | `pedantic`    | `complexity`  |
    | `E714`     | `not-is-test`                                       | `pedantic`    | `complexity`  |
    | `EXE004`   | `shebang-leading-whitespace`                        | `correctness` | `suspicious`  |
    | `F403`     | `star-import`                                       | `restriction` | `pedantic`    |
    | `F405`     | `possibly-undefined-name-with-star-import`          | `restriction` | `pedantic`    |
    | `FBT001`   | `boolean-annotated-positional-parameter`            | `pedantic`    | `restriction` |
    | `FBT002`   | `boolean-positional-parameter-default`              | `pedantic`    | `restriction` |
    | `FBT003`   | `boolean-positional-value-in-call`                  | `pedantic`    | `restriction` |
    | `FIX001`   | `line-contains-fixme`                               | `pedantic`    | `restriction` |
    | `FIX002`   | `line-contains-todo`                                | `pedantic`    | `restriction` |
    | `FIX003`   | `line-contains-xxx`                                 | `pedantic`    | `restriction` |
    | `FIX004`   | `line-contains-hack`                                | `pedantic`    | `restriction` |
    | `FURB129`  | `readlines-in-for`                                  | `complexity`  | `performance` |
    | `FURB145`  | `slice-copy`                                        | `style`       | `complexity`  |
    | `FURB154`  | `consecutive-global-or-nonlocal-statements`         | `formatting`  | `restriction` |
    | `FURB192`  | `sorted-min-max`                                    | `complexity`  | `performance` |
    | `G202`     | `logging-redundant-exc-info`                        | `style`       | `complexity`  |
    | `I002`     | `missing-required-import`                           | `pedantic`    | `restriction` |
    | `ICN002`   | `banned-import-alias`                               | `pedantic`    | `restriction` |
    | `ICN003`   | `banned-import-from`                                | `pedantic`    | `restriction` |
    | `ISC001`   | `single-line-implicit-string-concatenation`         | `restriction` | `pedantic`    |
    | `ISC002`   | `multi-line-implicit-string-concatenation`          | `formatting`  | `restriction` |
    | `PD003`    | `pandas-use-of-dot-is-null`                         | `style`       | `pedantic`    |
    | `PD004`    | `pandas-use-of-dot-not-null`                        | `style`       | `pedantic`    |
    | `PGH003`   | `blanket-type-ignore`                               | `restriction` | `pedantic`    |
    | `PIE804`   | `unnecessary-dict-kwargs`                           | `style`       | `complexity`  |
    | `PIE807`   | `reimplemented-container-builtin`                   | `complexity`  | `style`       |
    | `PLC0414`  | `useless-import-alias`                              | `complexity`  | `pedantic`    |
    | `PLC2401`  | `non-ascii-name`                                    | `pedantic`    | `restriction` |
    | `PLC2403`  | `non-ascii-import-name`                             | `pedantic`    | `restriction` |
    | `PLE0302`  | `unexpected-special-method-signature`               | `pedantic`    | `suspicious`  |
    | `PLE2514`  | `unescaped-null-character`                          | `suspicious`  | `correctness` |
    | `PLR0202`  | `non-decorator-classmethod`                         | `style`       | `complexity`  |
    | `PLR0203`  | `non-decorator-staticmethod`                        | `style`       | `complexity`  |
    | `PLR0904`  | `too-many-public-methods`                           | `pedantic`    | `restriction` |
    | `PLR0911`  | `too-many-return-statements`                        | `pedantic`    | `restriction` |
    | `PLR0912`  | `too-many-branches`                                 | `pedantic`    | `restriction` |
    | `PLR0913`  | `too-many-parameters`                               | `pedantic`    | `restriction` |
    | `PLR0914`  | `too-many-locals`                                   | `pedantic`    | `restriction` |
    | `PLR0915`  | `too-many-statements`                               | `pedantic`    | `restriction` |
    | `PLR0916`  | `too-many-boolean-expressions`                      | `pedantic`    | `restriction` |
    | `PLR0917`  | `too-many-positional-parameters`                    | `pedantic`    | `restriction` |
    | `PLR1702`  | `too-many-nested-blocks`                            | `pedantic`    | `restriction` |
    | `PLW0120`  | `useless-else-on-loop`                              | `suspicious`  | `complexity`  |
    | `PLW0717`  | `too-many-statements-in-try-clause`                 | `pedantic`    | `restriction` |
    | `PLW1514`  | `unspecified-encoding`                              | `pedantic`    | `suspicious`  |
    | `PT001`    | `pytest-fixture-incorrect-parentheses-style`        | `pedantic`    | `restriction` |
    | `PT003`    | `pytest-extraneous-scope-function`                  | `pedantic`    | `complexity`  |
    | `PT006`    | `pytest-parametrize-names-wrong-type`               | `pedantic`    | `restriction` |
    | `PT007`    | `pytest-parametrize-values-wrong-type`              | `pedantic`    | `restriction` |
    | `PT016`    | `pytest-fail-without-message`                       | `pedantic`    | `restriction` |
    | `PT018`    | `pytest-composite-assertion`                        | `pedantic`    | `restriction` |
    | `PT023`    | `pytest-incorrect-mark-parentheses-style`           | `pedantic`    | `restriction` |
    | `PT028`    | `pytest-parameter-with-default-value`               | `suspicious`  | `pedantic`    |
    | `PTH201`   | `path-constructor-current-directory`                | `pedantic`    | `complexity`  |
    | `PYI001`   | `public-type-var-in-stub`                           | `style`       | `suspicious`  |
    | `PYI032`   | `any-eq-ne-annotation`                              | `style`       | `suspicious`  |
    | `PYI061`   | `redundant-none-literal`                            | `style`       | `complexity`  |
    | `RSE102`   | `unnecessary-paren-on-raise-exception`              | `pedantic`    | `restriction` |
    | `RUF001`   | `ambiguous-unicode-character-string`                | `security`    | `pedantic`    |
    | `RUF002`   | `ambiguous-unicode-character-docstring`             | `security`    | `pedantic`    |
    | `RUF003`   | `ambiguous-unicode-character-comment`               | `security`    | `pedantic`    |
    | `RUF021`   | `unclear-boolean-precedence`                        | `pedantic`    | `style`       |
    | `RUF031`   | `incorrectly-parenthesized-tuple-in-subscript`      | `pedantic`    | `restriction` |
    | `RUF041`   | `unnecessary-nested-literal`                        | `style`       | `complexity`  |
    | `RUF047`   | `needless-else`                                     | `style`       | `complexity`  |
    | `RUF067`   | `non-empty-init-module`                             | `pedantic`    | `restriction` |
    | `RUF069`   | `float-equality-comparison`                         | `suspicious`  | `pedantic`    |
    | `RUF105`   | `noqa-comments`                                     | `pedantic`    | `style`       |
    | `RUF201`   | `rule-codes-in-selectors`                           | `pedantic`    | `style`       |
    | `S102`     | `exec`                                              | `security`    | `pedantic`    |
    | `S103`     | `bad-file-permissions`                              | `security`    | `pedantic`    |
    | `S104`     | `hardcoded-bind-all-interfaces`                     | `security`    | `pedantic`    |
    | `S105`     | `hardcoded-password-string`                         | `security`    | `pedantic`    |
    | `S106`     | `hardcoded-password-argument`                       | `security`    | `pedantic`    |
    | `S107`     | `hardcoded-password-parameter-default`              | `security`    | `pedantic`    |
    | `S108`     | `hardcoded-temp-file`                               | `security`    | `pedantic`    |
    | `S113`     | `request-without-timeout`                           | `security`    | `pedantic`    |
    | `S201`     | `flask-debug-true`                                  | `security`    | `pedantic`    |
    | `S202`     | `tarfile-unsafe-members`                            | `security`    | `pedantic`    |
    | `S301`     | `suspicious-pickle-usage`                           | `security`    | `pedantic`    |
    | `S302`     | `suspicious-marshal-usage`                          | `security`    | `pedantic`    |
    | `S303`     | `suspicious-insecure-hash-usage`                    | `security`    | `pedantic`    |
    | `S304`     | `suspicious-insecure-cipher-usage`                  | `security`    | `pedantic`    |
    | `S305`     | `suspicious-insecure-cipher-mode-usage`             | `security`    | `pedantic`    |
    | `S306`     | `suspicious-mktemp-usage`                           | `security`    | `suspicious`  |
    | `S307`     | `eval`                                              | `security`    | `pedantic`    |
    | `S308`     | `suspicious-mark-safe-usage`                        | `security`    | `pedantic`    |
    | `S310`     | `suspicious-url-open-usage`                         | `security`    | `pedantic`    |
    | `S311`     | `suspicious-non-cryptographic-random-usage`         | `security`    | `restriction` |
    | `S312`     | `suspicious-telnetlib-usage`                        | `security`    | `pedantic`    |
    | `S313`     | `suspicious-xmlc-element-tree-usage`                | `security`    | `pedantic`    |
    | `S314`     | `suspicious-xml-element-tree-usage`                 | `security`    | `pedantic`    |
    | `S315`     | `suspicious-xml-expat-reader-usage`                 | `security`    | `pedantic`    |
    | `S316`     | `suspicious-xml-expat-builder-usage`                | `security`    | `pedantic`    |
    | `S317`     | `suspicious-xml-sax-usage`                          | `security`    | `pedantic`    |
    | `S318`     | `suspicious-xml-mini-dom-usage`                     | `security`    | `pedantic`    |
    | `S319`     | `suspicious-xml-pull-dom-usage`                     | `security`    | `pedantic`    |
    | `S321`     | `suspicious-ftplib-usage`                           | `security`    | `pedantic`    |
    | `S323`     | `suspicious-unverified-context-usage`               | `security`    | `suspicious`  |
    | `S324`     | `hashlib-insecure-hash-function`                    | `security`    | `pedantic`    |
    | `S401`     | `suspicious-telnetlib-import`                       | `security`    | `suspicious`  |
    | `S402`     | `suspicious-ftplib-import`                          | `security`    | `restriction` |
    | `S403`     | `suspicious-pickle-import`                          | `security`    | `restriction` |
    | `S404`     | `suspicious-subprocess-import`                      | `security`    | `restriction` |
    | `S405`     | `suspicious-xml-etree-import`                       | `security`    | `restriction` |
    | `S406`     | `suspicious-xml-sax-import`                         | `security`    | `restriction` |
    | `S407`     | `suspicious-xml-expat-import`                       | `security`    | `restriction` |
    | `S408`     | `suspicious-xml-minidom-import`                     | `security`    | `restriction` |
    | `S409`     | `suspicious-xml-pulldom-import`                     | `security`    | `restriction` |
    | `S411`     | `suspicious-xmlrpc-import`                          | `security`    | `restriction` |
    | `S412`     | `suspicious-httpoxy-import`                         | `security`    | `restriction` |
    | `S413`     | `suspicious-pycrypto-import`                        | `security`    | `restriction` |
    | `S415`     | `suspicious-pyghmi-import`                          | `security`    | `restriction` |
    | `S501`     | `request-with-no-cert-validation`                   | `security`    | `suspicious`  |
    | `S502`     | `ssl-insecure-version`                              | `security`    | `suspicious`  |
    | `S503`     | `ssl-with-bad-defaults`                             | `security`    | `suspicious`  |
    | `S504`     | `ssl-with-no-version`                               | `security`    | `suspicious`  |
    | `S505`     | `weak-cryptographic-key`                            | `security`    | `suspicious`  |
    | `S506`     | `unsafe-yaml-load`                                  | `security`    | `suspicious`  |
    | `S507`     | `ssh-no-host-key-verification`                      | `security`    | `suspicious`  |
    | `S508`     | `snmp-insecure-version`                             | `security`    | `suspicious`  |
    | `S509`     | `snmp-weak-cryptography`                            | `security`    | `suspicious`  |
    | `S601`     | `paramiko-call`                                     | `security`    | `pedantic`    |
    | `S602`     | `subprocess-popen-with-shell-equals-true`           | `security`    | `pedantic`    |
    | `S603`     | `subprocess-without-shell-equals-true`              | `security`    | `pedantic`    |
    | `S604`     | `call-with-shell-equals-true`                       | `security`    | `pedantic`    |
    | `S605`     | `start-process-with-a-shell`                        | `security`    | `pedantic`    |
    | `S606`     | `start-process-with-no-shell`                       | `security`    | `pedantic`    |
    | `S607`     | `start-process-with-partial-path`                   | `security`    | `pedantic`    |
    | `S608`     | `suspicious-sql-string-construction`                | `security`    | `pedantic`    |
    | `S609`     | `unix-command-wildcard-injection`                   | `security`    | `pedantic`    |
    | `S610`     | `django-extra`                                      | `security`    | `pedantic`    |
    | `S611`     | `django-raw-sql`                                    | `security`    | `pedantic`    |
    | `S612`     | `logging-config-insecure-listen`                    | `security`    | `pedantic`    |
    | `S701`     | `jinja2-autoescape-false`                           | `security`    | `pedantic`    |
    | `S702`     | `mako-templates`                                    | `security`    | `pedantic`    |
    | `S704`     | `unsafe-markup-use`                                 | `security`    | `pedantic`    |
    | `SIM102`   | `collapsible-if`                                    | `complexity`  | `style`       |
    | `SIM114`   | `if-with-identical-branches`                        | `suspicious`  | `style`       |
    | `SIM118`   | `in-dict-keys`                                      | `complexity`  | `pedantic`    |
    | `SIM222`   | `expr-or-true`                                      | `correctness` | `complexity`  |
    | `SIM223`   | `expr-and-false`                                    | `correctness` | `complexity`  |
    | `SIM910`   | `dict-get-with-none-default`                        | `pedantic`    | `complexity`  |
    | `TD001`    | `invalid-todo-tag`                                  | `pedantic`    | `restriction` |
    | `TD002`    | `missing-todo-author`                               | `pedantic`    | `restriction` |
    | `TD003`    | `missing-todo-link`                                 | `pedantic`    | `restriction` |
    | `TD004`    | `missing-todo-colon`                                | `pedantic`    | `restriction` |
    | `TD005`    | `missing-todo-description`                          | `pedantic`    | `restriction` |
    | `TD006`    | `invalid-todo-capitalization`                       | `pedantic`    | `restriction` |
    | `TD007`    | `missing-space-after-todo-colon`                    | `pedantic`    | `formatting`  |
    | `UP001`    | `useless-metaclass-type`                            | `style`       | `complexity`  |
    | `UP003`    | `type-of-primitive`                                 | `style`       | `complexity`  |
    | `UP007`    | `non-pep604-annotation-union`                       | `style`       | `complexity`  |
    | `UP008`    | `redundant-super-arguments`                         | `style`       | `complexity`  |
    | `UP011`    | `lru-cache-call-without-arguments`                  | `style`       | `complexity`  |
    | `UP013`    | `functional-typed-dict`                             | `pedantic`    | `style`       |
    | `UP015`    | `redundant-open-modes`                              | `pedantic`    | `complexity`  |
    | `UP018`    | `unnecessary-literal-constructor`                   | `style`       | `complexity`  |
    | `UP028`    | `yield-in-for-loop`                                 | `style`       | `complexity`  |
    | `UP031`    | `printf-string-formatting`                          | `style`       | `complexity`  |
    | `UP033`    | `lru-cache-with-maxsize-none`                       | `style`       | `complexity`  |
    | `UP037`    | `quoted-annotation`                                 | `correctness` | `complexity`  |
    | `UP039`    | `unnecessary-class-parentheses`                     | `style`       | `formatting`  |
    | `UP045`    | `non-pep604-annotation-optional`                    | `style`       | `complexity`  |
    | `UP050`    | `useless-class-metaclass-type`                      | `correctness` | `complexity`  |
    | —          | `tarfile-ignore-zeros-true`                         | `security`    | `pedantic`    |

    </details>

- \[`flake8-comprehensions`\] Split `reversed(sorted(...))` out of `C413` in preview ([#31727](https://github.com/astral-sh/ruff/pull/31727))

- \[`flake8-comprehensions`\] Split `sum`, `min`, and `max` out of `C419` ([#31731](https://github.com/astral-sh/ruff/pull/31731))

- \[`ruff`\] Restrict `RUF038` to type definitions ([#31665](https://github.com/astral-sh/ruff/pull/31665))

### Bug fixes

- Discard stale lexer errors when re-lexing a logical line ([#31671](https://github.com/astral-sh/ruff/pull/31671))
- Keep comments before a mapping capture stable across formatting passes ([#31754](https://github.com/astral-sh/ruff/pull/31754))
- Preserve implicit parentheses when re-lexing a logical line ([#31815](https://github.com/astral-sh/ruff/pull/31815))
- Recognize `elif TYPE_CHECKING` clauses as type-checking blocks ([#31841](https://github.com/astral-sh/ruff/pull/31841))
- Reject parenthesized operands in complex match patterns ([#31844](https://github.com/astral-sh/ruff/pull/31844))
- \[`pyupgrade`\] Avoid diagnostics for `TypeVar`s with unpacked keywords (`UP040`, `UP046`, `UP047`) ([#31961](https://github.com/astral-sh/ruff/pull/31961))
- \[`refurb`\] Ignore async functions for `FURB118` ([#31803](https://github.com/astral-sh/ruff/pull/31803))
- \[`ruff`\] Avoid turning a `__all__` tuple into a parenthesized expression (`RUF068`) ([#30274](https://github.com/astral-sh/ruff/pull/30274))

### Performance

- Avoid quadratic comment placement by sharing parser tokens ([#31976](https://github.com/astral-sh/ruff/pull/31976))
- Avoid rescanning comprehension filters when placing comments ([#31981](https://github.com/astral-sh/ruff/pull/31981))
- Allow the compiler to inline `walk_expr` into visitors ([#31938](https://github.com/astral-sh/ruff/pull/31938), [#31939](https://github.com/astral-sh/ruff/pull/31939))
- Lex numeric literals as ASCII bytes ([#31966](https://github.com/astral-sh/ruff/pull/31966))
- Reuse parser tokens to place comments around names and strings ([#31980](https://github.com/astral-sh/ruff/pull/31980))
- Simplify comment placement using shared parser tokens ([#31989](https://github.com/astral-sh/ruff/pull/31989))

### Documentation

- Update categorization guidelines ([#31707](https://github.com/astral-sh/ruff/pull/31707))
- \[`flake8-simplify`\] Fix misleading example (`SIM107`) ([#26973](https://github.com/astral-sh/ruff/pull/26973))

### Contributors

- [@charliermarsh](https://github.com/charliermarsh)
- [@MichaReiser](https://github.com/MichaReiser)
- [@Joosboy](https://github.com/Joosboy)
- [@lerebear](https://github.com/lerebear)
- [@shehryaur](https://github.com/shehryaur)
- [@ntBre](https://github.com/ntBre)
- [@PCTEJA](https://github.com/PCTEJA)
- [@buhanec](https://github.com/buhanec)

## 0.17.7

Released on 2026-12-10.

### Preview features

- Support PEP 723 inline script configuration ([#29768](https://github.com/astral-sh/ruff/pull/29768), [#30607](https://github.com/astral-sh/ruff/pull/30607), [#30835](https://github.com/astral-sh/ruff/pull/30835), [#30836](https://github.com/astral-sh/ruff/pull/30836), [#30584](https://github.com/astral-sh/ruff/pull/30584), [#30615](https://github.com/astral-sh/ruff/pull/30615), [#30609](https://github.com/astral-sh/ruff/pull/30609))
- \[`pedantic`\] Implement `empty-percent-format-cell` ([#31156](https://github.com/astral-sh/ruff/pull/31156))
- \[`pycodestyle`\] Use the `indent-width` setting in `E111` and `E114` ([#28305](https://github.com/astral-sh/ruff/pull/28305))

### Bug fixes

- Escape diagnostic messages and paths in GitHub Actions and Azure Pipelines output ([#30831](https://github.com/astral-sh/ruff/pull/30831))
- Fix unpacking operands in Python 3.15 dict comprehensions and generators ([#30881](https://github.com/astral-sh/ruff/pull/30881))
- \[`flake8-pie`\] Preserve parentheses when simplifying nested dictionary unpacking (`PIE804`) ([#30629](https://github.com/astral-sh/ruff/pull/30629))
- Reject invalid unpacking when only the left operand is parenthesized ([#30889](https://github.com/astral-sh/ruff/pull/30889))
- Report missing parentheses around `yield` and generator expressions ([#31192](https://github.com/astral-sh/ruff/pull/31192))
- Rescan after a file event queue overflow in `ruff check --watch` ([#31373](https://github.com/astral-sh/ruff/pull/31373))
- Retain global preview mode in Ruff settings and the server ([#30576](https://github.com/astral-sh/ruff/pull/30576))
- \[`ruff`\] Skip unused suppression checks when a file fails to parse (`RUF100`) ([#31422](https://github.com/astral-sh/ruff/pull/31422))
- Sort parser diagnostics before merging them with lexer errors ([#31636](https://github.com/astral-sh/ruff/pull/31636))
- \[`fastapi`\] Don't depend on other fixes being applied (`FAST002`) ([#29678](https://github.com/astral-sh/ruff/pull/29678))
- \[`flake8-bugbear`\] Detect jumps in nested branches (`B012`) ([#30421](https://github.com/astral-sh/ruff/pull/30421))
- \[`flake8-bugbear`\] Preserve non-name exception expressions in fix (`B014`) ([#31587](https://github.com/astral-sh/ruff/pull/31587))
- \[`isort`\] Ignore trailing comma when splitting aliased imports (`I001`) ([#29693](https://github.com/astral-sh/ruff/pull/29693))
- \[`pep8-naming`\] Allow trailing underscores in class names (`N801`) ([#31130](https://github.com/astral-sh/ruff/pull/31130))
- \[`pydoclint`\] Stop parsing parameters at unknown NumPy and Google section headings (`DOC102`) ([#30148](https://github.com/astral-sh/ruff/pull/30148))
- \[`pyflakes`\] Report loop variables in nested branches shadowing imports (`F402`) ([#30937](https://github.com/astral-sh/ruff/pull/30937))
- \[`pylint`\] Allow `global` statements that skip an enclosing binding (`PLW0602`) ([#29832](https://github.com/astral-sh/ruff/pull/29832))
- \[`pylint`\] Check additional comprehension clauses (`PLR1736`) ([#30320](https://github.com/astral-sh/ruff/pull/30320))
- \[`pylint`\] Handle chained assignments in `eq-without-hash` (`PLW1641`) ([#30991](https://github.com/astral-sh/ruff/pull/30991))
- \[`ruff`\] Honor `noqa` suppressions for `needless-else` (`RUF047`) ([#29671](https://github.com/astral-sh/ruff/pull/29671))
- \[`ruff`\] Avoid flagging assignments inside `with` when the `yield` is outside (`RUF070`) ([#31054](https://github.com/astral-sh/ruff/pull/31054))
- \[`pylint`\] Flag `from` imports that resolve to the current module (`PLW0406`) ([#31034](https://github.com/astral-sh/ruff/pull/31034))

### Rule changes

- Recognize `frozendict.fromkeys` as immutable (`B008`, `B039`, `RUF009`) ([#30890](https://github.com/astral-sh/ruff/pull/30890))

- \[`fastapi`\] Avoid false positive for `Depends` shortcut (`FAST003`) ([#30570](https://github.com/astral-sh/ruff/pull/30570))

- \[`ruff`\] Clarify that `invalid-rule-code` also applies to rule names (`RUF102`) ([#30657](https://github.com/astral-sh/ruff/pull/30657))

- Improve the names of 196 lint rules ([#30465](https://github.com/astral-sh/ruff/pull/30465), [#30471](https://github.com/astral-sh/ruff/pull/30471), [#30475](https://github.com/astral-sh/ruff/pull/30475), [#30476](https://github.com/astral-sh/ruff/pull/30476), [#30477](https://github.com/astral-sh/ruff/pull/30477), [#30479](https://github.com/astral-sh/ruff/pull/30479), [#30482](https://github.com/astral-sh/ruff/pull/30482), [#30544](https://github.com/astral-sh/ruff/pull/30544), [#30660](https://github.com/astral-sh/ruff/pull/30660))

    <details markdown="1">
    <summary>Renamed rules</summary>

    | Code       | Old name                                            | New name                                                |
    | ---------- | --------------------------------------------------- | ------------------------------------------------------- |
    | `A002`     | `builtin-argument-shadowing`                        | `builtin-parameter-shadowing`                           |
    | `A006`     | `builtin-lambda-argument-shadowing`                 | `builtin-lambda-parameter-shadowing`                    |
    | `ANN001`   | `missing-type-function-argument`                    | `unannotated-parameter`                                 |
    | `ANN002`   | `missing-type-args`                                 | `unannotated-args`                                      |
    | `ANN003`   | `missing-type-kwargs`                               | `unannotated-kwargs`                                    |
    | `ANN201`   | `missing-return-type-public-function`               | `missing-return-annotation-for-public-function`         |
    | `ANN202`   | `missing-return-type-private-function`              | `missing-return-annotation-for-private-function`        |
    | `ANN204`   | `missing-return-type-special-method`                | `missing-return-annotation-for-special-method`          |
    | `ANN205`   | `missing-return-type-static-method`                 | `missing-return-annotation-for-static-method`           |
    | `ANN206`   | `missing-return-type-class-method`                  | `missing-return-annotation-for-class-method`            |
    | `ARG001`   | `unused-function-argument`                          | `unused-function-parameter`                             |
    | `ARG002`   | `unused-method-argument`                            | `unused-method-parameter`                               |
    | `ARG003`   | `unused-class-method-argument`                      | `unused-class-method-parameter`                         |
    | `ARG004`   | `unused-static-method-argument`                     | `unused-static-method-parameter`                        |
    | `ARG005`   | `unused-lambda-argument`                            | `unused-lambda-parameter`                               |
    | `ASYNC105` | `trio-sync-call`                                    | `trio-call-not-awaited`                                 |
    | `ASYNC240` | `blocking-path-method-in-async-function`            | `blocking-path-call-in-async-function`                  |
    | `B005`     | `strip-with-multi-characters`                       | `strip-with-duplicate-characters`                       |
    | `B006`     | `mutable-argument-default`                          | `mutable-parameter-default`                             |
    | `B008`     | `function-call-in-default-argument`                 | `function-call-in-parameter-default`                    |
    | `B009`     | `get-attr-with-constant`                            | `getattr-with-constant`                                 |
    | `B010`     | `set-attr-with-constant`                            | `setattr-with-constant`                                 |
    | `B017`     | `assert-raises-exception`                           | `assert-raises-exception-or-base-exception`             |
    | `B026`     | `star-arg-unpacking-after-keyword-arg`              | `star-arg-after-keyword`                                |
    | `B034`     | `re-sub-positional-args`                            | `re-sub-positional-arguments`                           |
    | `B043`     | `del-attr-with-constant`                            | `delattr-with-constant`                                 |
    | `BLE001`   | `blind-except`                                      | `catch-exception-or-base-exception`                     |
    | `COM819`   | `prohibited-trailing-comma`                         | `unnecessary-trailing-comma`                            |
    | `D201`     | `blank-line-before-function`                        | `blank-line-before-function-docstring`                  |
    | `D202`     | `blank-line-after-function`                         | `blank-line-after-function-docstring`                   |
    | `D203`     | `incorrect-blank-line-before-class`                 | `incorrect-blank-line-before-class-docstring`           |
    | `D204`     | `incorrect-blank-line-after-class`                  | `incorrect-blank-line-after-class-docstring`            |
    | `D205`     | `missing-blank-line-after-summary`                  | `incorrect-blank-line-after-docstring-summary`          |
    | `D207`     | `under-indentation`                                 | `under-indented-docstring-line`                         |
    | `D208`     | `over-indentation`                                  | `over-indented-docstring-line`                          |
    | `D209`     | `new-line-after-last-paragraph`                     | `missing-newline-after-last-docstring-paragraph`        |
    | `D210`     | `surrounding-whitespace`                            | `whitespace-around-docstring-text`                      |
    | `D211`     | `blank-line-before-class`                           | `blank-line-before-class-docstring`                     |
    | `D212`     | `multi-line-summary-first-line`                     | `multiline-docstring-summary-on-separate-line`          |
    | `D213`     | `multi-line-summary-second-line`                    | `multiline-docstring-summary-on-first-line`             |
    | `D214`     | `overindented-section`                              | `over-indented-docstring-section`                       |
    | `D215`     | `overindented-section-underline`                    | `over-indented-docstring-section-underline`             |
    | `D300`     | `triple-single-quotes`                              | `unconventional-docstring-quotes`                       |
    | `D400`     | `missing-trailing-period`                           | `docstring-summary-without-period`                      |
    | `D401`     | `non-imperative-mood`                               | `non-imperative-docstring-summary`                      |
    | `D403`     | `first-word-uncapitalized`                          | `docstring-starts-with-lowercase-letter`                |
    | `D405`     | `non-capitalized-section-name`                      | `incorrectly-capitalized-docstring-section-name`        |
    | `D406`     | `missing-new-line-after-section-name`               | `missing-newline-after-docstring-section-name`          |
    | `D407`     | `missing-dashed-underline-after-section`            | `missing-docstring-section-underline`                   |
    | `D408`     | `missing-section-underline-after-name`              | `blank-line-before-docstring-section-underline`         |
    | `D409`     | `mismatched-section-underline-length`               | `incorrect-docstring-section-underline-length`          |
    | `D410`     | `no-blank-line-after-section`                       | `missing-blank-line-after-docstring-section`            |
    | `D411`     | `no-blank-line-before-section`                      | `missing-blank-line-before-docstring-section`           |
    | `D412`     | `blank-lines-between-header-and-content`            | `extra-blank-line-before-docstring-section-content`     |
    | `D413`     | `missing-blank-line-after-last-section`             | `missing-blank-line-after-last-docstring-section`       |
    | `D415`     | `missing-terminal-punctuation`                      | `docstring-summary-without-terminal-punctuation`        |
    | `D416`     | `missing-section-name-colon`                        | `docstring-section-name-without-colon`                  |
    | `D417`     | `undocumented-param`                                | `undocumented-parameter`                                |
    | `D420`     | `incorrect-section-order`                           | `incorrect-docstring-section-order`                     |
    | `DOC102`   | `docstring-extraneous-parameter`                    | `extraneous-docstring-parameter`                        |
    | `DOC201`   | `docstring-missing-returns`                         | `missing-docstring-returns-section`                     |
    | `DOC202`   | `docstring-extraneous-returns`                      | `extraneous-docstring-returns-section`                  |
    | `DOC402`   | `docstring-missing-yields`                          | `missing-docstring-yields-section`                      |
    | `DOC403`   | `docstring-extraneous-yields`                       | `extraneous-docstring-yields-section`                   |
    | `DOC501`   | `docstring-missing-exception`                       | `undocumented-raised-exception`                         |
    | `DOC502`   | `docstring-extraneous-exception`                    | `extraneous-docstring-exception`                        |
    | `E211`     | `whitespace-before-parameters`                      | `whitespace-before-open-bracket`                        |
    | `E251`     | `unexpected-spaces-around-keyword-parameter-equals` | `unexpected-spaces-around-argument-or-parameter-equals` |
    | `E301`     | `blank-line-between-methods`                        | `missing-blank-line-before-method`                      |
    | `E302`     | `blank-lines-top-level`                             | `missing-blank-lines-before-top-level-definition`       |
    | `E305`     | `blank-lines-after-function-or-class`               | `missing-blank-lines-after-top-level-definition`        |
    | `E306`     | `blank-lines-before-nested-definition`              | `missing-blank-line-before-nested-definition`           |
    | `EM101`    | `raw-string-in-exception`                           | `string-literal-in-exception`                           |
    | `EM103`    | `dot-format-in-exception`                           | `str-format-in-exception`                               |
    | `EXE001`   | `shebang-not-executable`                            | `non-executable-file-with-shebang`                      |
    | `EXE002`   | `shebang-missing-executable-file`                   | `executable-file-without-shebang`                       |
    | `F403`     | `undefined-local-with-import-star`                  | `star-import`                                           |
    | `F405`     | `undefined-local-with-import-star-usage`            | `possibly-undefined-name-with-star-import`              |
    | `F406`     | `undefined-local-with-nested-import-star-usage`     | `non-module-level-star-import`                          |
    | `F501`     | `percent-format-invalid-format`                     | `percent-format-invalid-syntax`                         |
    | `F504`     | `percent-format-extra-named-arguments`              | `percent-format-unused-named-arguments`                 |
    | `F521`     | `string-dot-format-invalid-format`                  | `str-format-invalid-syntax`                             |
    | `F522`     | `string-dot-format-extra-named-arguments`           | `str-format-unused-keyword-arguments`                   |
    | `F523`     | `string-dot-format-extra-positional-arguments`      | `str-format-unused-positional-arguments`                |
    | `F524`     | `string-dot-format-missing-arguments`               | `str-format-missing-arguments`                          |
    | `F525`     | `string-dot-format-mixing-automatic`                | `str-format-mixed-placeholder-numbering`                |
    | `FBT001`   | `boolean-type-hint-positional-argument`             | `boolean-annotated-positional-parameter`                |
    | `FBT002`   | `boolean-default-value-positional-argument`         | `boolean-positional-parameter-default`                  |
    | `FLY002`   | `static-join-to-f-string`                           | `unnecessary-str-join`                                  |
    | `FURB101`  | `read-whole-file`                                   | `manual-path-read`                                      |
    | `FURB103`  | `write-whole-file`                                  | `manual-path-write`                                     |
    | `FURB110`  | `if-exp-instead-of-or-operator`                     | `if-expr-with-body-as-condition`                        |
    | `FURB116`  | `f-string-number-format`                            | `sliced-integer-base-conversion`                        |
    | `FURB152`  | `math-constant`                                     | `hardcoded-math-constant`                               |
    | `FURB154`  | `repeated-global`                                   | `consecutive-global-or-nonlocal-statements`             |
    | `G001`     | `logging-string-format`                             | `logging-str-format`                                    |
    | `G201`     | `logging-exc-info`                                  | `logging-error-with-exc-info`                           |
    | `INT001`   | `f-string-in-get-text-func-call`                    | `f-string-in-gettext-call`                              |
    | `INT002`   | `format-in-get-text-func-call`                      | `str-format-in-gettext-call`                            |
    | `INT003`   | `printf-in-get-text-func-call`                      | `printf-in-gettext-call`                                |
    | `LOG002`   | `invalid-get-logger-argument`                       | `file-path-as-logger-name`                              |
    | `LOG004`   | `log-exception-outside-except-handler`              | `logging-exception-outside-except-handler`              |
    | `LOG007`   | `exception-without-exc-info`                        | `logging-exception-with-falsy-exc-info`                 |
    | `LOG009`   | `undocumented-warn`                                 | `logging-warn-constant`                                 |
    | `LOG014`   | `exc-info-outside-except-handler`                   | `logging-exc-info-outside-except-handler`               |
    | `N801`     | `invalid-class-name`                                | `non-camel-case-class-name`                             |
    | `N802`     | `invalid-function-name`                             | `non-lowercase-function-name`                           |
    | `N803`     | `invalid-argument-name`                             | `non-lowercase-parameter-name`                          |
    | `N804`     | `invalid-first-argument-name-for-class-method`      | `class-method-receiver-not-named-cls`                   |
    | `N805`     | `invalid-first-argument-name-for-method`            | `instance-method-receiver-not-named-self`               |
    | `N813`     | `camelcase-imported-as-lowercase`                   | `camel-case-imported-as-lowercase`                      |
    | `N814`     | `camelcase-imported-as-constant`                    | `camel-case-imported-as-constant`                       |
    | `N817`     | `camelcase-imported-as-acronym`                     | `camel-case-imported-as-acronym`                        |
    | `N818`     | `error-suffix-on-exception-name`                    | `exception-class-without-error-suffix`                  |
    | `PLE0211`  | `no-method-argument`                                | `method-without-parameters`                             |
    | `PLE1205`  | `logging-too-many-args`                             | `logging-too-many-arguments`                            |
    | `PLE1206`  | `logging-too-few-args`                              | `logging-too-few-arguments`                             |
    | `PLE1507`  | `invalid-envvar-value`                              | `invalid-getenv-key`                                    |
    | `PLE2510`  | `invalid-character-backspace`                       | `unescaped-backspace-character`                         |
    | `PLE2512`  | `invalid-character-sub`                             | `unescaped-substitute-character`                        |
    | `PLE2513`  | `invalid-character-esc`                             | `unescaped-escape-character`                            |
    | `PLE2514`  | `invalid-character-nul`                             | `unescaped-null-character`                              |
    | `PLE2515`  | `invalid-character-zero-width-space`                | `unescaped-zero-width-space-character`                  |
    | `PLR0202`  | `no-classmethod-decorator`                          | `non-decorator-classmethod`                             |
    | `PLR0203`  | `no-staticmethod-decorator`                         | `non-decorator-staticmethod`                            |
    | `PLR0913`  | `too-many-arguments`                                | `too-many-parameters`                                   |
    | `PLR0917`  | `too-many-positional-arguments`                     | `too-many-positional-parameters`                        |
    | `PLR1704`  | `redefined-argument-from-local`                     | `redefined-parameter-from-local`                        |
    | `PLR1708`  | `stop-iteration-return`                             | `raise-stop-iteration-in-generator`                     |
    | `PLR6301`  | `no-self-use`                                       | `unused-self`                                           |
    | `PLW0129`  | `assert-on-string-literal`                          | `assert-string-literal`                                 |
    | `PLW0211`  | `bad-staticmethod-argument`                         | `bad-staticmethod-parameter`                            |
    | `PLW2901`  | `redefined-loop-name`                               | `redefined-for-or-with-target`                          |
    | `PT002`    | `pytest-fixture-positional-args`                    | `pytest-fixture-positional-arguments`                   |
    | `PT019`    | `pytest-fixture-param-without-value`                | `pytest-fixture-parameter-without-value`                |
    | `PT026`    | `pytest-use-fixtures-without-parameters`            | `pytest-use-fixtures-without-arguments`                 |
    | `PT028`    | `pytest-parameter-with-default-argument`            | `pytest-parameter-with-default-value`                   |
    | `PYI001`   | `unprefixed-type-param`                             | `public-type-var-in-stub`                               |
    | `PYI003`   | `unrecognized-version-info-check`                   | `unrecognized-version-info-check-in-stub`               |
    | `PYI004`   | `patch-version-comparison`                          | `patch-version-comparison-in-stub`                      |
    | `PYI005`   | `wrong-tuple-length-version-comparison`             | `wrong-tuple-length-version-comparison-in-stub`         |
    | `PYI007`   | `unrecognized-platform-check`                       | `unrecognized-platform-check-in-stub`                   |
    | `PYI008`   | `unrecognized-platform-name`                        | `unrecognized-platform-name-in-stub`                    |
    | `PYI011`   | `typed-argument-default-in-stub`                    | `complex-default-for-annotated-parameter-in-stub`       |
    | `PYI012`   | `pass-in-class-body`                                | `pass-in-stub-class-body`                               |
    | `PYI014`   | `argument-default-in-stub`                          | `complex-default-for-unannotated-parameter-in-stub`     |
    | `PYI026`   | `type-alias-without-annotation`                     | `unannotated-type-alias-in-stub`                        |
    | `PYI050`   | `no-return-argument-annotation-in-stub`             | `parameter-annotated-with-no-return`                    |
    | `PYI051`   | `redundant-literal-union`                           | `literal-union-with-supertype`                          |
    | `PYI053`   | `string-or-bytes-too-long`                          | `string-or-bytes-too-long-in-stub`                      |
    | `PYI054`   | `numeric-literal-too-long`                          | `numeric-literal-too-long-in-stub`                      |
    | `PYI057`   | `byte-string-usage`                                 | `deprecated-byte-string-type`                           |
    | `PYI058`   | `generator-return-from-iter-method`                 | `iter-method-with-generator-return-annotation`          |
    | `RET505`   | `superfluous-else-return`                           | `unnecessary-else-after-return`                         |
    | `RET506`   | `superfluous-else-raise`                            | `unnecessary-else-after-raise`                          |
    | `RET507`   | `superfluous-else-continue`                         | `unnecessary-else-after-continue`                       |
    | `RET508`   | `superfluous-else-break`                            | `unnecessary-else-after-break`                          |
    | `RUF008`   | `mutable-dataclass-default`                         | `mutable-dataclass-field-default`                       |
    | `RUF009`   | `function-call-in-dataclass-default-argument`       | `function-call-in-dataclass-field-default`              |
    | `RUF021`   | `parenthesize-chained-operators`                    | `unclear-boolean-precedence`                            |
    | `RUF027`   | `missing-f-string-syntax`                           | `possibly-missing-f-string-prefix`                      |
    | `RUF034`   | `useless-if-else`                                   | `if-expr-with-identical-branches`                       |
    | `RUF040`   | `invalid-assert-message-literal-argument`           | `non-string-literal-as-assert-message`                  |
    | `RUF061`   | `legacy-form-pytest-raises`                         | `pytest-legacy-callable-form`                           |
    | `RUF100`   | `unused-noqa`                                       | `unused-suppression-comment`                            |
    | `RUF101`   | `redirected-noqa`                                   | `renamed-rule-in-suppression-comment`                   |
    | `RUF102`   | `invalid-rule-code`                                 | `unknown-rule-in-suppression-comment`                   |
    | `S102`     | `exec-builtin`                                      | `exec`                                                  |
    | `S106`     | `hardcoded-password-func-arg`                       | `hardcoded-password-argument`                           |
    | `S107`     | `hardcoded-password-default`                        | `hardcoded-password-parameter-default`                  |
    | `S307`     | `suspicious-eval-usage`                             | `eval`                                                  |
    | `S312`     | `suspicious-telnet-usage`                           | `suspicious-telnetlib-usage`                            |
    | `S321`     | `suspicious-ftp-lib-usage`                          | `suspicious-ftplib-usage`                               |
    | `S608`     | `hardcoded-sql-expression`                          | `suspicious-sql-string-construction`                    |
    | `SIM108`   | `if-else-block-instead-of-if-exp`                   | `if-else-assignment-to-same-variable`                   |
    | `SIM113`   | `enumerate-for-loop`                                | `manual-loop-counter`                                   |
    | `SIM114`   | `if-with-same-arms`                                 | `if-with-identical-branches`                            |
    | `SIM115`   | `open-file-with-context-handler`                    | `open-file-without-context-manager`                     |
    | `SIM212`   | `if-expr-with-twisted-arms`                         | `if-expr-with-negated-else-as-condition`                |
    | `T203`     | `p-print`                                           | `pprint`                                                |
    | `TC006`    | `runtime-cast-value`                                | `cast-with-unquoted-type`                               |
    | `TRY002`   | `raise-vanilla-class`                               | `raise-exception-or-base-exception`                     |
    | `TRY003`   | `raise-vanilla-args`                                | `raise-exception-with-message`                          |
    | `TRY400`   | `error-instead-of-exception`                        | `logging-error-instead-of-exception`                    |
    | `TRY401`   | `verbose-log-message`                               | `redundant-exception-in-logging-message`                |
    | `UP008`    | `super-call-with-parameters`                        | `redundant-super-arguments`                             |
    | `UP011`    | `lru-cache-without-parameters`                      | `lru-cache-call-without-arguments`                      |
    | `UP013`    | `convert-typed-dict-functional-to-class`            | `functional-typed-dict`                                 |
    | `UP014`    | `convert-named-tuple-functional-to-class`           | `functional-named-tuple`                                |
    | `UP018`    | `native-literals`                                   | `unnecessary-literal-constructor`                       |
    | `UP021`    | `replace-universal-newlines`                        | `subprocess-run-with-universal-newlines`                |
    | `UP022`    | `replace-stdout-stderr`                             | `subprocess-run-with-piped-stdout-and-stderr`           |
    | `UP030`    | `format-literals`                                   | `unnecessary-positional-str-format-indices`             |
    | `UP032`    | `f-string`                                          | `str-format`                                            |
    | `UP042`    | `replace-str-enum`                                  | `manual-str-enum`                                       |
    | `UP043`    | `unnecessary-default-type-args`                     | `unnecessary-default-type-arguments`                    |

    </details>

### Performance

- Avoid per-character style lookups in diagnostic rendering ([#30944](https://github.com/astral-sh/ruff/pull/30944))
- Avoid quadratic fingerprint generation in GitLab reports ([#30724](https://github.com/astral-sh/ruff/pull/30724))
- Decode consecutive escapes in bytes literals without repeated searches ([#30729](https://github.com/astral-sh/ruff/pull/30729))
- Speed up normalization of snippet text in diagnostic rendering ([#30878](https://github.com/astral-sh/ruff/pull/30878))

### CLI

- Include rule names in warning and error messages ([#30575](https://github.com/astral-sh/ruff/pull/30575))

### Documentation

- Add OpenGraph unfurl image to docs ([#22839](https://github.com/astral-sh/ruff/pull/22839))
- Fix `PTH208` and `RUF056` documentation examples ([#31039](https://github.com/astral-sh/ruff/pull/31039))
- Remove Markdown support instructions for `ruff-pre-commit` ([#30979](https://github.com/astral-sh/ruff/pull/30979))
- \[`airflow`\] Fix `AIR003` documentation example ([#31624](https://github.com/astral-sh/ruff/pull/31624))
- \[`flake8-pyi`\] Document fix safety for `docstring-in-stub` (`PYI021`) ([#31374](https://github.com/astral-sh/ruff/pull/31374))
- \[`pylint`\] Fix `PLR0912` documentation example ([#31371](https://github.com/astral-sh/ruff/pull/31371))
- \[`pyupgrade`\] Clarify `UP006` fix safety ([#30843](https://github.com/astral-sh/ruff/pull/30843))
- \[`refurb`\] Document fix safety for `delete-full-slice` (`FURB131`) ([#31379](https://github.com/astral-sh/ruff/pull/31379))
- \[`refurb`\] Document fix safety for `implicit-cwd` (`FURB177`) ([#31380](https://github.com/astral-sh/ruff/pull/31380))
- \[`ruff`\] Document fix safety for `unused-unpacked-variable` (`RUF059`) ([#31382](https://github.com/astral-sh/ruff/pull/31382))
- \[`ruff`\] Fix `RUF043` documentation example ([#31199](https://github.com/astral-sh/ruff/pull/31199))
- \[`ruff`\] Fix `RUF104` documentation example ([#31375](https://github.com/astral-sh/ruff/pull/31375))
- \[`ruff`\] Make examples error out-of-the-box (`RUF026`, `RUF032`, `RUF039`, `RUF041`, `RUF045`, `RUF055`, `RUF064`) ([#30581](https://github.com/astral-sh/ruff/pull/30581))
- \[`pylint`\] Note that `__hash__` is unsound for mutable classes (`PLW1641`) ([#31264](https://github.com/astral-sh/ruff/pull/31264))
- Use dark colors for the rule legend in dark mode ([#30754](https://github.com/astral-sh/ruff/pull/30754))

### Contributors

- [@MichaReiser](https://github.com/MichaReiser)
- [@baltasarblanco](https://github.com/baltasarblanco)
- [@shehryaur](https://github.com/shehryaur)
- [@KainanP](https://github.com/KainanP)
- [@AlexxRussell](https://github.com/AlexxRussell)
- [@cheeto734](https://github.com/cheeto734)
- [@chris-buckminster](https://github.com/chris-buckminster)
- [@Aschenbath](https://github.com/Aschenbath)
- [@charliermarsh](https://github.com/charliermarsh)
- [@fixfon](https://github.com/fixfon)
- [@MANOGNYA24](https://github.com/MANOGNYA24)
- [@tamird](https://github.com/tamird)
- [@SohamShrivastava](https://github.com/SohamShrivastava)
- [@CYJienn](https://github.com/CYJienn)
- [@vivodi](https://github.com/vivodi)
- [@LUX-ETVERITAS](https://github.com/LUX-ETVERITAS)
- [@sbc100](https://github.com/sbc100)
- [@hector2394](https://github.com/hector2394)
- [@cwkang1998](https://github.com/cwkang1998)
- [@Yoruxyv](https://github.com/Yoruxyv)
- [@DrSkyle](https://github.com/DrSkyle)
- [@Wimpykid1a](https://github.com/Wimpykid1a)
- [@dualfroz](https://github.com/dualfroz)
- [@janosh](https://github.com/janosh)
- [@ntBre](https://github.com/ntBre)

## 0.17.6

Released on 2026-11-19.

### Preview features

- \[`flake8-type-checking`\] Add a fix for `runtime-string-union` (`TC010`) ([#15635](https://github.com/astral-sh/ruff/pull/15635))

### Bug fixes

- Fix handling of parenthesized duplicate items (`B033`, `RUF068`) ([#30493](https://github.com/astral-sh/ruff/pull/30493))
- \[`pyflakes`\] Fix false negative when a name is assigned more than once (`F823`) ([#30524](https://github.com/astral-sh/ruff/pull/30524))
- \[`pylint`\] Avoid false positive when collection is modified in loop (`PLR1733`, `PLR1736`) ([#30466](https://github.com/astral-sh/ruff/pull/30466))
- \[`ruff`\] Avoid syntax error in `useless-finally` fix for inline `try` bodies (`RUF072`) ([#30349](https://github.com/astral-sh/ruff/pull/30349))
- Treat relative imports from `.__future__` as ordinary imports ([#30260](https://github.com/astral-sh/ruff/pull/30260))

### Rule changes

- \[`flake8-simplify`\] Avoid redundant `bool` wrappers in `SIM208` fixes ([#30457](https://github.com/astral-sh/ruff/pull/30457))
- \[`pyflakes`\] Ignore `__traceback_hide__` in `unused-variable` (`F841`) ([#29600](https://github.com/astral-sh/ruff/pull/29600))

### Performance

- Decode in-memory notebooks directly from their source string ([#30385](https://github.com/astral-sh/ruff/pull/30385))
- Short-circuit exact qualified-name checks ([#30058](https://github.com/astral-sh/ruff/pull/30058))
- Stream JSON diagnostics to the output writer ([#30384](https://github.com/astral-sh/ruff/pull/30384))

### Documentation

- Fix the multiline string example in Known Deviations from Black ([#30447](https://github.com/astral-sh/ruff/pull/30447))
- Include the category in individual rule documentation pages ([#30503](https://github.com/astral-sh/ruff/pull/30503))

### Other changes

- Update Rust toolchain to 1.100 and MSRV to 1.98 ([#30416](https://github.com/astral-sh/ruff/pull/30416))

### Contributors

- [@pseudo-usama](https://github.com/pseudo-usama)
- [@G26karthik](https://github.com/G26karthik)
- [@MichaReiser](https://github.com/MichaReiser)
- [@apathydevil](https://github.com/apathydevil)
- [@Shivansh-S17](https://github.com/Shivansh-S17)
- [@charliermarsh](https://github.com/charliermarsh)
- [@ntBre](https://github.com/ntBre)
- [@anujdas](https://github.com/anujdas)
- [@chammika](https://github.com/chammika)
- [@imryanthedev](https://github.com/imryanthedev)
- [@Daverball](https://github.com/Daverball)

## 0.17.5

Released on 2026-11-12.

### Preview features

- Redirect renamed rules ([#30081](https://github.com/astral-sh/ruff/pull/30081))
- \[`flake8-async`\] Implement `pytest-raises-exception-group` (`ASYNC401`) ([#28772](https://github.com/astral-sh/ruff/pull/28772))
- \[`flake8-logging-format`\] Mark `G004` fix as unsafe ([#30087](https://github.com/astral-sh/ruff/pull/30087))
- \[`pylint`\] Implement `no-method-argument` (`PLE0211`) ([#29748](https://github.com/astral-sh/ruff/pull/29748))
- \[`refurb`\] Do not offer fix when `write` is nested in an expression (`FURB103`) ([#29789](https://github.com/astral-sh/ruff/pull/29789))
- \[`ruff`\] Add `renamed-rule` (`RUF202`) ([#30079](https://github.com/astral-sh/ruff/pull/30079))
- \[`ruff`\] Expand `redirected-noqa` to other suppression comments (`RUF101`) ([#30078](https://github.com/astral-sh/ruff/pull/30078))

### Bug fixes

- Avoid crashing when Ruff logs to a closed stderr pipe ([#30209](https://github.com/astral-sh/ruff/pull/30209))
- Fix fixes that add or remove a keyword argument with a parenthesized value ([#30189](https://github.com/astral-sh/ruff/pull/30189))
- \[`flake8-import-conventions`\] Avoid shadowing names when fixing import aliases (`ICN001`) ([#30035](https://github.com/astral-sh/ruff/pull/30035))
- \[`flake8-bugbear`\] Fix `B010` autofix for parenthesized `setattr` calls ([#30168](https://github.com/astral-sh/ruff/pull/30168))
- \[`flake8-pyi`\] Fix `PYI034` autofix for parenthesized `self` annotations ([#30173](https://github.com/astral-sh/ruff/pull/30173))
- \[`pyupgrade`\] Fix `UP031` duplicating closing parentheses around the format string ([#30172](https://github.com/astral-sh/ruff/pull/30172))

### Rule changes

- \[`flake8-bugbear`\] Ignore frozen dataclass instantiations (`B008`) ([#29231](https://github.com/astral-sh/ruff/pull/29231))

### Performance

- Various performance improvements ([#30375](https://github.com/astral-sh/ruff/pull/30375), [#30211](https://github.com/astral-sh/ruff/pull/30211), [#30368](https://github.com/astral-sh/ruff/pull/30368), [#30259](https://github.com/astral-sh/ruff/pull/30259), [#30354](https://github.com/astral-sh/ruff/pull/30354), [#30115](https://github.com/astral-sh/ruff/pull/30115), [#30133](https://github.com/astral-sh/ruff/pull/30133), [#30132](https://github.com/astral-sh/ruff/pull/30132), [#30358](https://github.com/astral-sh/ruff/pull/30358), [#30135](https://github.com/astral-sh/ruff/pull/30135), [#30369](https://github.com/astral-sh/ruff/pull/30369), [#30351](https://github.com/astral-sh/ruff/pull/30351), [#30352](https://github.com/astral-sh/ruff/pull/30352), [#30347](https://github.com/astral-sh/ruff/pull/30347), [#30379](https://github.com/astral-sh/ruff/pull/30379), [#30328](https://github.com/astral-sh/ruff/pull/30328), [#30329](https://github.com/astral-sh/ruff/pull/30329), [#29446](https://github.com/astral-sh/ruff/pull/29446))

### Other changes

- Fix FreeBSD source builds with libc 0.2.190 ([#30176](https://github.com/astral-sh/ruff/pull/30176))

### Contributors

- [@rajveer3x](https://github.com/rajveer3x)
- [@tjkuson](https://github.com/tjkuson)
- [@hugehoo](https://github.com/hugehoo)
- [@hector2394](https://github.com/hector2394)
- [@ansh-rohilla](https://github.com/ansh-rohilla)
- [@mati-caliz](https://github.com/mati-caliz)
- [@yxshee](https://github.com/yxshee)
- [@charliermarsh](https://github.com/charliermarsh)
- [@MichaReiser](https://github.com/MichaReiser)
- [@GeorgiaPreda](https://github.com/GeorgiaPreda)
- [@G26karthik](https://github.com/G26karthik)
- [@ntBre](https://github.com/ntBre)
- [@s-cork](https://github.com/s-cork)

## 0.17.4

Released on 2026-11-05.

### Preview features

- \[`flake8-logging-format`\] Avoid behavior changes and syntax errors in fixes (`G004`) ([#27419](https://github.com/astral-sh/ruff/pull/27419))
- \[`security`\] Implement `tarfile-ignore-zeros-true` ([#28680](https://github.com/astral-sh/ruff/pull/28680))

### Bug fixes

- Accept a bare raise before a semicolon ([#29761](https://github.com/astral-sh/ruff/pull/29761))
- Allow match identifiers after a semicolon ([#29760](https://github.com/astral-sh/ruff/pull/29760))
- Fix panic on BOM-prefixed files in diagnostic renderer ([#30017](https://github.com/astral-sh/ruff/pull/30017))
- \[`flake8-simplify`\] Report collapsible `elif` clauses after a multi-statement `if` branch (`SIM102`) ([#29814](https://github.com/astral-sh/ruff/pull/29814))

### Rule changes

- Show more nonprinting characters in diagnostic fix diffs ([#30062](https://github.com/astral-sh/ruff/pull/30062))

### Performance

- Coalesce source slices when formatting attributes ([#29841](https://github.com/astral-sh/ruff/pull/29841))
- Collect return statements with a statement-only visitor ([#29911](https://github.com/astral-sh/ruff/pull/29911))
- \[`pyflakes`\] Defer value comparisons for repeated dictionary keys (`F601`, `F602`) ([#29739](https://github.com/astral-sh/ruff/pull/29739))
- Format node fields directly when comment handling is unnecessary ([#29853](https://github.com/astral-sh/ruff/pull/29853))
- Reduce formatter source-slice overhead ([#29855](https://github.com/astral-sh/ruff/pull/29855))
- Reuse a callee's qualified name across lint rules ([#29916](https://github.com/astral-sh/ruff/pull/29916))
- Skip invalid string character checks when the source contains none ([#29883](https://github.com/astral-sh/ruff/pull/29883))
- Use a Bloom filter for formatter comment lookups ([#29852](https://github.com/astral-sh/ruff/pull/29852))
- Use a concrete buffer for ordinary writes ([#29819](https://github.com/astral-sh/ruff/pull/29819))

### CLI

- Give `NO_COLOR` precedence in Ruff and ty diagnostics ([#29898](https://github.com/astral-sh/ruff/pull/29898))
- Honor `CLICOLOR=0` in Ruff and ty diagnostics ([#29910](https://github.com/astral-sh/ruff/pull/29910))

### Documentation

- Correct the documented `version` and `src` defaults for `ruff-action` ([#29880](https://github.com/astral-sh/ruff/pull/29880))
- \[`flake8-bugbear`\] Make `B014` example error out-of-the-box ([#29941](https://github.com/astral-sh/ruff/pull/29941))
- \[`flake8-no-pep420`\] Document preview behavior (`INP001`) ([#29764](https://github.com/astral-sh/ruff/pull/29764))
- \[`isort`\] Expand `I001` documentation ([#29843](https://github.com/astral-sh/ruff/pull/29843))

### Other changes

- [syntax-errors] Extend `__debug__` write check to attribute targets ([#27908](https://github.com/astral-sh/ruff/pull/27908))

### Contributors

- [@fixfon](https://github.com/fixfon)
- [@hirehamir](https://github.com/hirehamir)
- [@MichaReiser](https://github.com/MichaReiser)
- [@saberoueslati](https://github.com/saberoueslati)
- [@mangod12](https://github.com/mangod12)
- [@Sacrimento](https://github.com/Sacrimento)
- [@AlexWaygood](https://github.com/AlexWaygood)
- [@mulaihonglixihonglixi-web](https://github.com/mulaihonglixihonglixi-web)
- [@adarrevah](https://github.com/adarrevah)
- [@charliermarsh](https://github.com/charliermarsh)
- [@shan3520](https://github.com/shan3520)
- [@halcyon-past](https://github.com/halcyon-past)

## 0.17.3

Released on 2026-10-26.

### Preview features

- \[`suspicious`\] Add `shared-clock-mock` ([#29074](https://github.com/astral-sh/ruff/pull/29074))

### Bug fixes

- \[`pyupgrade`\] Avoid incorrect conversions to f-strings (`UP032`) ([#25485](https://github.com/astral-sh/ruff/pull/25485))

### Performance

- Buffer stdout in `ruff format` ([#29631](https://github.com/astral-sh/ruff/pull/29631))
- Specialize ASCII identifier lexing ([#29503](https://github.com/astral-sh/ruff/pull/29503))
- Speed up identifier and keyword lexing ([#29463](https://github.com/astral-sh/ruff/pull/29463))

### Documentation

- \[`flake8-bandit`\] Describe what the rule actually checks for `httpx` (`S113`) ([#27936](https://github.com/astral-sh/ruff/pull/27936))

### Contributors

- [@itsvedantkumar](https://github.com/itsvedantkumar)
- [@charliermarsh](https://github.com/charliermarsh)
- [@anishgirianish](https://github.com/anishgirianish)

## 0.17.2

Released on 2026-10-22.

### Preview features

- \[`complexity`\] Add `unnecessary-regular-expression-compile` ([#25533](https://github.com/astral-sh/ruff/pull/25533))

### Bug fixes

- Avoid syntax errors for type variables with starred constraints (`UP040`, `UP046`, `UP047`, `RUF053`) ([#28362](https://github.com/astral-sh/ruff/pull/28362))
- \[`pydocstyle`\] Treat backslash-escaped `*args` and `**kwargs` as documented (`D417`) ([#29536](https://github.com/astral-sh/ruff/pull/29536))
- \[`pylint`\] Avoid false positive on starred elements (`PLE0643`) ([#29483](https://github.com/astral-sh/ruff/pull/29483))
- \[`pylint`\] Mark fixes unsafe when deleting comments (`PLR5501`, `PLW0120`) ([#29414](https://github.com/astral-sh/ruff/pull/29414))
- \[`pyupgrade`\] Mark fix unsafe when deleting comments (`UP035`) ([#29413](https://github.com/astral-sh/ruff/pull/29413))

### Performance

- Avoid intermediate names in lint name resolution ([#29506](https://github.com/astral-sh/ruff/pull/29506))
- Prefilter bidirectional Unicode checks by UTF-8 leading bytes ([#29561](https://github.com/astral-sh/ruff/pull/29561))
- Share postfix parsing and reduce expression copies ([#29480](https://github.com/astral-sh/ruff/pull/29480))

### Configuration

- \[`pylint`\] Add a configurable allowlist for `magic-value-comparison` (`PLR2004`) ([#18961](https://github.com/astral-sh/ruff/pull/18961))

### Documentation

- Clarify documentation and correct stale guidance ([#29374](https://github.com/astral-sh/ruff/pull/29374))
- \[`pyupgrade`\] Remove mentions of variance related to fix safety (`UP040`, `UP047`) ([#29592](https://github.com/astral-sh/ruff/pull/29592))

### Contributors

- [@fixfon](https://github.com/fixfon)
- [@MichaReiser](https://github.com/MichaReiser)
- [@zaniebot](https://github.com/zaniebot)
- [@FrancescoPezzella](https://github.com/FrancescoPezzella)
- [@anishgirianish](https://github.com/anishgirianish)
- [@rajveer3x](https://github.com/rajveer3x)
- [@charliermarsh](https://github.com/charliermarsh)
- [@LckyLike](https://github.com/LckyLke)
- [@DaniBodor](https://github.com/DaniBodor)

## 0.17.1

Released on 2026-10-15.

### Preview features

- \[`pycodestyle`\] Don't treat `None`, `True`, or `False` as keywords (`E271`-`E274`) ([#29322](https://github.com/astral-sh/ruff/pull/29322))

### Bug fixes

- Fix dedent with multiple leading comments ([#29382](https://github.com/astral-sh/ruff/pull/29382))
- \[`flake8-pyi`\] Detect legacy positional-only parameters in `__new__` methods (`PYI063`) ([#28502](https://github.com/astral-sh/ruff/pull/28502))
- \[`flake8-pyi`\] Fix false positives on quoted annotations (`PYI036`) ([#29274](https://github.com/astral-sh/ruff/pull/29274))
- \[`perflint`\] Avoid invalid comprehension suggestions (`PERF401`, `PERF403`) ([#29366](https://github.com/astral-sh/ruff/pull/29366))

### Rule changes

- Treat more `collections` and `weakref` containers as mutable ([#29213](https://github.com/astral-sh/ruff/pull/29213))

### Documentation

- \[`flake8-import-conventions`\] Update default and example `aliases` ([#29333](https://github.com/astral-sh/ruff/pull/29333))

### Contributors

- [@fixfon](https://github.com/fixfon)
- [@mmaxjr](https://github.com/mmaxjr)
- [@joshuavetos](https://github.com/joshuavetos)
- [@nekomario28](https://github.com/nekomario28)
- [@ntBre](https://github.com/ntBre)
- [@shan3520](https://github.com/shan3520)

## 0.17.0

Released on 2026-10-09.

The executables in our macOS and Windows release archives and `ruff` wheels are now code-signed.
macOS executables are signed with an Apple Developer ID certificate and notarized by Apple. Windows
executables have timestamped Authenticode signatures from Azure Artifact Signing. This enables
verification of the release publisher and binary integrity, supports publisher-based allowlisting,
and should reduce security warnings and antivirus false positives.

### Breaking changes

- Update the default and latest Python versions for 3.15 ([#28792](https://github.com/astral-sh/ruff/pull/28792))

    Ruff now defaults to Python 3.11 instead of 3.10 when no Python version is configured through
    [`target-version`](https://docs.astral.sh/ruff/settings/#target-version) or
    [`requires-python`](https://docs.astral.sh/ruff/configuration/#inferring-the-python-version). When
    checking for syntax errors without a configured Python version, Ruff now defaults to Python 3.15
    instead of 3.14.

- Update the default rule set ([#28786](https://github.com/astral-sh/ruff/pull/28786))

    Several of the `flake8-datetimez` rules
    ([`DTZ001`](https://docs.astral.sh/ruff/rules/call-datetime-without-tzinfo/),
    [`DTZ005`](https://docs.astral.sh/ruff/rules/call-datetime-now-without-tzinfo/),
    [`DTZ006`](https://docs.astral.sh/ruff/rules/call-datetime-fromtimestamp/),
    [`DTZ007`](https://docs.astral.sh/ruff/rules/call-datetime-strptime-without-zone/),
    [`DTZ011`](https://docs.astral.sh/ruff/rules/call-date-today/),
    [`DTZ012`](https://docs.astral.sh/ruff/rules/call-date-fromtimestamp/), and
    [`DTZ901`](https://docs.astral.sh/ruff/rules/datetime-min-max/)) are no longer enabled by default,
    while [`undefined-local-with-nested-import-star-usage`](https://docs.astral.sh/ruff/rules/undefined-local-with-nested-import-star-usage/)
    (`F406`), which corresponds to a syntax error, is now enabled by default.

- Update Rust crate quick-junit to 0.8.0 ([#27295](https://github.com/astral-sh/ruff/pull/27295))

    JUnit output now uses a `skipped` attribute instead of `disabled` on `<testsuite>` elements and
    includes a `skipped` attribute on the root `<testsuites>` element.

- \[`flake8-import-conventions`\] Add `datetime as dt` as a conventional alias (`ICN001`) ([#28790](https://github.com/astral-sh/ruff/pull/28790))

- Support Unicode dummy variable names ([#28722](https://github.com/astral-sh/ruff/pull/28722))

    The default [`lint.dummy-variable-rgx`](https://docs.astral.sh/ruff/settings/#lint_dummy-variable-rgx)
    now recognizes underscore-prefixed Unicode names, such as `_次`, as dummy variables.

- Update to Unicode 17 ([#21229](https://github.com/astral-sh/ruff/pull/21229), [#28784](https://github.com/astral-sh/ruff/pull/28784))

    Ruff now uses Unicode 17 data for identifier normalization and named character escapes (`"\N{...}"`).

- Always show unsafe and display-only fixes in the CLI ([#27810](https://github.com/astral-sh/ruff/pull/27810))

    The default `full` output format now shows unsafe fixes and suggestions requiring manual review,
    regardless of the [`unsafe-fixes`](https://docs.astral.sh/ruff/settings/#unsafe-fixes) setting.
    Actually applying unsafe fixes still requires explicit opt-in.

- Remove the Python dependency from conda-forge builds ([conda-forge/ruff-feedstock#361](https://github.com/conda-forge/ruff-feedstock/pull/361))

    The conda-forge build no longer depends on Python, now supports linux-riscv64, win-arm64, and
    linux-ppc64le platforms, and now includes shell completions. However, no longer depending on
    Python means that `python -m ruff` and `import ruff` will no longer work. Use `ruff` directly from
    `PATH` instead. PyPI installations and those from the standalone installer are unaffected.

- Remove support for ruff-lsp ([#28750](https://github.com/astral-sh/ruff/pull/28750))

    Support for `ruff-lsp`, the legacy Python language server [deprecated in Ruff
    v0.9.5](https://github.com/astral-sh/ruff/releases/tag/0.9.5), has been removed. The Ruff VS Code
    extension now always uses the native language server; `ruff.nativeServer` is deprecated and
    ignored. See the [migration guide](https://docs.astral.sh/ruff/editors/migration/).

### Stabilization

The following rules have been stabilized and are no longer in preview:

- [`lazy-import-mismatch`](https://docs.astral.sh/ruff/rules/lazy-import-mismatch) (`TID254`)
- [`lazy-import-immediately-resolved`](https://docs.astral.sh/ruff/rules/lazy-import-immediately-resolved)
    (`TID255`)
- [`os-path-commonprefix`](https://docs.astral.sh/ruff/rules/os-path-commonprefix) (`RUF071`)

The following behaviors have been stabilized:

- The formatter, [`unsorted-imports`](https://docs.astral.sh/ruff/rules/unsorted-imports/) (`I001`),
    [`line-too-long`](https://docs.astral.sh/ruff/rules/line-too-long/) (`E501`), and
    [`doc-line-too-long`](https://docs.astral.sh/ruff/rules/doc-line-too-long/) (`W505`) now
    consistently ignore trailing pragma comments when computing line length. This resolved several
    bugs involving interactions between these rules
    ([#27313](https://github.com/astral-sh/ruff/pull/27313)) but may also cause existing imports to be
    reformatted and was thus classified as a breaking change.

### Preview features

- \[`flake8-bugbear`\] Report the method name and a more precise range (`B005`) ([#27050](https://github.com/astral-sh/ruff/pull/27050))
- \[`refurb`\] Mark fix unsafe and move to `suspicious` (`FURB152`) ([#28405](https://github.com/astral-sh/ruff/pull/28405))
- \[`ruff`\] Allow docstrings in strict mode (`RUF067`) ([#28679](https://github.com/astral-sh/ruff/pull/28679))

### Bug fixes

- \[`flake8-builtins`\] Expand checks in class scopes (`A001`) ([#29076](https://github.com/astral-sh/ruff/pull/29076))
- \[`flake8-self`\] Allow private access on `object.__new__(cls)` instances (`SLF001`) ([#29001](https://github.com/astral-sh/ruff/pull/29001))
- \[`flake8-tidy-imports`\] Skip `lazy-import-mismatch` in stubs (`TID254`) ([#29095](https://github.com/astral-sh/ruff/pull/29095))
- \[`flake8-type-checking`\] Add the notion of runtime-ambiguous references ([#26508](https://github.com/astral-sh/ruff/pull/26508))
- \[`flake8-type-checking`\] Never flag annotations in function scopes ([#29183](https://github.com/astral-sh/ruff/pull/29183))
- \[`pyflakes`\] Mark the fix as unsafe when it creates a docstring (`F541`) ([#28258](https://github.com/astral-sh/ruff/pull/28258))
- \[`pylint`\] Preserve trailing comments in `useless-return` fix (`PLR1711`) ([#29180](https://github.com/astral-sh/ruff/pull/29180))
- \[`ruff`\] Avoid false positive when `pytest.raises` is used in a `with` statement (`RUF061`) ([#28186](https://github.com/astral-sh/ruff/pull/28186))

### Rule changes

- \[`pyupgrade`\] Suggest `typing.TypeForm` on Python 3.15 (`UP035`) ([#29084](https://github.com/astral-sh/ruff/pull/29084))

### Contributors

- [@DeviousCardi](https://github.com/DeviousCardi)
- [@hugehoo](https://github.com/hugehoo)
- [@nekomario28](https://github.com/nekomario28)
- [@Daverball](https://github.com/Daverball)
- [@Viicos](https://github.com/Viicos)
- [@DebadityaHait](https://github.com/DebadityaHait)
- [@saberoueslati](https://github.com/saberoueslati)
- [@baltasarblanco](https://github.com/baltasarblanco)
- [@yxshee](https://github.com/yxshee)
- [@lognd](https://github.com/lognd)
- [@dor-sr](https://github.com/dor-sr)

## 0.16.x

See [changelogs/0.16.x](./changelogs/0.16.x.md)

## 0.15.x

See [changelogs/0.15.x](./changelogs/0.15.x.md)

## 0.14.x

See [changelogs/0.14.x](./changelogs/0.14.x.md)

## 0.13.x

See [changelogs/0.13.x](./changelogs/0.13.x.md)

## 0.12.x

See [changelogs/0.12.x](./changelogs/0.12.x.md)

## 0.11.x

See [changelogs/0.11.x](./changelogs/0.11.x.md)

## 0.10.x

See [changelogs/0.10.x](./changelogs/0.10.x.md)

## 0.9.x

See [changelogs/0.9.x](./changelogs/0.9.x.md)

## 0.8.x

See [changelogs/0.8.x](./changelogs/0.8.x.md)

## 0.7.x

See [changelogs/0.7.x](./changelogs/0.7.x.md)

## 0.6.x

See [changelogs/0.6.x](./changelogs/0.6.x.md)

## 0.5.x

See [changelogs/0.5.x](./changelogs/0.5.x.md)

## 0.4.x

See [changelogs/0.4.x](./changelogs/0.4.x.md)

## 0.3.x

See [changelogs/0.3.x](./changelogs/0.3.x.md)

## 0.2.x

See [changelogs/0.2.x](./changelogs/0.2.x.md)

## 0.1.x

See [changelogs/0.1.x](./changelogs/0.1.x.md)
