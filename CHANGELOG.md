# Changelog

## 0.17.7

Released on 2026-12-10.

### Preview features

- Add PEP 723 script support to `ruff check --add-noqa` and `--add-ignore` ([#30835](https://github.com/astral-sh/ruff/pull/30835))
- Add PEP 723 script support to `ruff check --show-settings` ([#30836](https://github.com/astral-sh/ruff/pull/30836))
- Add PEP 723 script support to `ruff format` ([#30607](https://github.com/astral-sh/ruff/pull/30607))
- Check Ruff rule selectors in inline script metadata ([#30615](https://github.com/astral-sh/ruff/pull/30615))
- Support PEP 723 script configuration in the LSP ([#30584](https://github.com/astral-sh/ruff/pull/30584))
- Support PEP 723 script settings in Ruff check ([#29768](https://github.com/astral-sh/ruff/pull/29768))
- \[`pedantic`\] Implement `empty-percent-format-cell` ([#31156](https://github.com/astral-sh/ruff/pull/31156))
- \[`pycodestyle`\] Use the `indent-width` setting in `E111` and `E114` ([#28305](https://github.com/astral-sh/ruff/pull/28305))

### Bug fixes

- Escape diagnostic messages and paths in GitHub Actions and Azure Pipelines output ([#30831](https://github.com/astral-sh/ruff/pull/30831))
- Fix unpacking operands in Python 3.15 dict comprehensions and generators ([#30881](https://github.com/astral-sh/ruff/pull/30881))
- Preserve parentheses when simplifying nested dictionary unpacking (PIE804) ([#30629](https://github.com/astral-sh/ruff/pull/30629))
- Reject invalid unpacking when only the left operand is parenthesized ([#30889](https://github.com/astral-sh/ruff/pull/30889))
- Report missing parentheses around `yield` and generator expressions ([#31192](https://github.com/astral-sh/ruff/pull/31192))
- Rescan after a file event queue overflow in `ruff check --watch` ([#31373](https://github.com/astral-sh/ruff/pull/31373))
- Retain global preview mode in Ruff settings and the server ([#30576](https://github.com/astral-sh/ruff/pull/30576))
- Skip unused suppression checks when a file fails to parse (`RUF100`) ([#31422](https://github.com/astral-sh/ruff/pull/31422))
- Sort parser diagnostics before merging them with lexer errors ([#31636](https://github.com/astral-sh/ruff/pull/31636))
- \[`fastapi`\] Don't depend on other fixes being applied (`FAST002`) ([#29678](https://github.com/astral-sh/ruff/pull/29678))
- \[`flake8-bugbear`\] Detect jumps in nested branches (`B012`) ([#30421](https://github.com/astral-sh/ruff/pull/30421))
- \[`flake8-bugbear`\] Preserve non-name exception expressions in fix (`B014`) ([#31587](https://github.com/astral-sh/ruff/pull/31587))
- \[`isort`\] Ignore trailing comma when splitting aliased imports (`I001`) ([#29693](https://github.com/astral-sh/ruff/pull/29693))
- \[`pep8-naming`\] Allow trailing underscores in class names (`N801`) ([#31130](https://github.com/astral-sh/ruff/pull/31130))
- \[`pydoclint`\] Stop parsing parameters at unknown NumPy and Google section headings (`DOC102`) ([#30148](https://github.com/astral-sh/ruff/pull/30148))
- \[`pylint`\] Allow `global` statements that skip an enclosing binding (`PLW0602`) ([#29832](https://github.com/astral-sh/ruff/pull/29832))
- \[`pylint`\] Check additional comprehension clauses (`PLR1736`) ([#30320](https://github.com/astral-sh/ruff/pull/30320))
- \[`pylint`\] Handle chained assignments in `eq-without-hash` (`PLW1641`) ([#30991](https://github.com/astral-sh/ruff/pull/30991))
- \[`ruff`\] Honor `noqa` suppressions for `needless-else` (`RUF047`) ([#29671](https://github.com/astral-sh/ruff/pull/29671))
- [ruff] Avoid flagging assignments inside with when the yield is outside (RUF070) ([#31054](https://github.com/astral-sh/ruff/pull/31054))
- [ty] Always use Ipy parse mode in notebooks ([#31322](https://github.com/astral-sh/ruff/pull/31322))
- fix(pylint): flag `from` imports that resolve to the current module (PLW0406) ([#31034](https://github.com/astral-sh/ruff/pull/31034))

### Rule changes

- Recognize `frozendict.fromkeys` as immutable ([#30890](https://github.com/astral-sh/ruff/pull/30890))
- Rename 12 exception and logging rules ([#30475](https://github.com/astral-sh/ruff/pull/30475))
- Rename 17 rules for expressions and control flow ([#30479](https://github.com/astral-sh/ruff/pull/30479))
- Rename 17 rules for library and builtin usage ([#30482](https://github.com/astral-sh/ruff/pull/30482))
- Rename 17 rules for source layout, imports, and directives ([#30477](https://github.com/astral-sh/ruff/pull/30477))
- Rename 19 additional documentation rules ([#30544](https://github.com/astral-sh/ruff/pull/30544))
- Rename 20 `pydocstyle` rules ([#30465](https://github.com/astral-sh/ruff/pull/30465))
- Rename 25 rules for definitions, naming, and typing ([#30476](https://github.com/astral-sh/ruff/pull/30476))
- Rename 60 additional lint rules ([#30660](https://github.com/astral-sh/ruff/pull/30660))
- Use Python API spellings in 11 rule names ([#30471](https://github.com/astral-sh/ruff/pull/30471))
- \[`fastapi`\] Avoid false positive for `Depends` shortcut (`FAST003`) ([#30570](https://github.com/astral-sh/ruff/pull/30570))
- \[`ruff`\] Clarify that `invalid-rule-code` also applies to rule names (`RUF102`) ([#30657](https://github.com/astral-sh/ruff/pull/30657))

### Performance

- Avoid per-character style lookups in `ruff_annotate_snippets` ([#30944](https://github.com/astral-sh/ruff/pull/30944))
- Reuse file data when rendering consecutive concise diagnostics ([#31085](https://github.com/astral-sh/ruff/pull/31085))
- Speed up normalization of snippet text in `ruff_annotate_snippets` ([#30878](https://github.com/astral-sh/ruff/pull/30878))

### CLI

- Include rule names in warning and error messages ([#30575](https://github.com/astral-sh/ruff/pull/30575))

### Documentation

- Add OpenGraph unfurl image to docs ([#22839](https://github.com/astral-sh/ruff/pull/22839))
- Document Ruff script configuration ([#30609](https://github.com/astral-sh/ruff/pull/30609))
- Make PTH208 and RUF056 documentation examples runnable ([#31039](https://github.com/astral-sh/ruff/pull/31039))
- Remove Markdown support instructions for ruff-pre-commit ([#30979](https://github.com/astral-sh/ruff/pull/30979))
- \[`airflow`\] Fix `AIR003` documentation example ([#31624](https://github.com/astral-sh/ruff/pull/31624))
- \[`flake8-pyi`\] Document fix safety for `docstring-in-stub` (`PYI021`) ([#31374](https://github.com/astral-sh/ruff/pull/31374))
- \[`pylint`\] Fix `PLR0912` documentation example ([#31371](https://github.com/astral-sh/ruff/pull/31371))
- \[`pyupgrade`\] Clarify `UP006` fix safety ([#30843](https://github.com/astral-sh/ruff/pull/30843))
- \[`refurb`\] Document fix safety for `delete-full-slice` (`FURB131`) ([#31379](https://github.com/astral-sh/ruff/pull/31379))
- \[`refurb`\] Document fix safety for `implicit-cwd` (`FURB177`) ([#31380](https://github.com/astral-sh/ruff/pull/31380))
- \[`ruff`\] Document fix safety for `unused-unpacked-variable` (`RUF059`) ([#31382](https://github.com/astral-sh/ruff/pull/31382))
- \[`ruff`\] Fix `RUF043` documentation example ([#31199](https://github.com/astral-sh/ruff/pull/31199))
- \[`ruff`\] Make `unmatched-suppression-comment` (`RUF104`) example trigger ([#31375](https://github.com/astral-sh/ruff/pull/31375))
- \[`ruff`\] Make examples error out-of-the-box (`RUF026`, `RUF032`, `RUF039`, `RUF041`, `RUF045`, `RUF055`, `RUF064`) ([#30581](https://github.com/astral-sh/ruff/pull/30581))
- docs(PLW1641): note that **hash** is unsound for mutable classes ([#31264](https://github.com/astral-sh/ruff/pull/31264))
- fix(docs): use dark colors for the rule legend ([#30754](https://github.com/astral-sh/ruff/pull/30754))

### Other changes

- Revert "[ty] Resolve diagnostic colors once per run of identically st… ([#30818](https://github.com/astral-sh/ruff/pull/30818))
- [pyflakes] Report loop variables in nested branches shadowing imports (F402) ([#30937](https://github.com/astral-sh/ruff/pull/30937))
- [ty] Update benchmark checker pins ([#31128](https://github.com/astral-sh/ruff/pull/31128))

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
