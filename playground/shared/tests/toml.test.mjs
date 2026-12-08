import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { completionContext, initSync, parse } from "toml_wasm";
import schema from "../../../ty.schema.json" with { type: "json" };
import { complete, configure, hover, validate } from "../src/toml.ts";

// Node can't fetch a file: URL. Use the same wasm-pack output as the worker.
initSync({
  module: readFileSync(
    new URL("../toml_wasm/toml_wasm_bg.wasm", import.meta.url),
  ),
});
await configure(schema);

async function accept(sample, label) {
  const text = sample.replace("|", "");
  const result = await complete(text, sample.indexOf("|"));
  const item = result?.items.find((item) => item.label === label);
  assert.ok(item, `Missing ${label} in ${sample}`);
  const { start, end } = result.range;
  return text.slice(0, start) + item.insertText + text.slice(end);
}

function parseSettings(text) {
  const { root, errors } = parse(text);
  assert.deepEqual(errors, []);
  function unpack({ value }) {
    if (Array.isArray(value)) return value.map(unpack);
    if (typeof value === "object") {
      if ("error" in value) assert.fail(value.error);
      return Object.fromEntries(
        value.entries.map(([k, , v]) => [k, unpack(v)]),
      );
    }
    return value;
  }
  return unpack(root);
}

async function markedText(text) {
  return (await validate(text)).map(({ range }) =>
    text.slice(range.start, range.end),
  );
}

test("WASM supplies the replacement range, spacing and quote style", () => {
  assert.equal(completionContext("# comment", 8), undefined);
  const before = "# 🐍\r\n[";
  assert.deepEqual(completionContext(before + " \t'env']", before.length), {
    path: [],
    existing: [],
    kind: "table",
    range: { start: before.length, end: before.length + 7 },
    prefix: " \t",
    quote: "'",
    suffix: "",
  });
});

test("a missing value doesn't prevent completion or validation in the next table", async () => {
  const prefix = "[environment]\npython-version =\n[rules]\n";
  assert.equal(
    await accept(prefix + "invalid-arg|", "invalid-argument-type"),
    prefix + "invalid-argument-type",
  );
  assert.deepEqual(await markedText(prefix + 'invalid-argument-type = "wat"'), [
    "=",
    '"wat"',
  ]);
  const fixed = await accept(prefix + 'invalid-argument-type = "w|"', '"warn"');
  assert.deepEqual(await markedText(fixed), ["="]);
  assert.deepEqual(
    await markedText(fixed.replace("version =", 'version = "3.14"')),
    [],
  );
});

test("completion edits only the relevant TOML token", async () => {
  assert.equal(await accept("[env|]", "environment"), "[environment]");
  for (const header of ["[[|", "[[over|", "[[over|]", "[[over|]]"]) {
    assert.equal(await accept(header, "overrides"), "[[overrides]]");
  }

  const version = "environment.python-version =";
  for (const value of [" '3.1|'", " |'3.12'", "| '3.12'"]) {
    const text = await accept(`${version}${value} # keep`, '"3.14"');
    assert.equal(text, `${version} '3.14' # keep`);
  }

  const boolean = "[analysis]\nstrict-equality-semantics = ";
  assert.equal(await accept(boolean + "f|", "false"), boolean + "false");
  assert.equal(await accept(boolean + "'f|'", "false"), boolean + "false");
});

test("hover describes the rule on the key and the severity on the value", async () => {
  const text =
    '# 🐍\r\n[[overrides]]\r\n[overrides.rules]\r\n"invalid-argument-type" = "warn"';
  const key = await hover(text, text.indexOf("argument"));
  assert.equal(
    text.slice(key.range.start, key.range.end),
    '"invalid-argument-type"',
  );
  assert.equal(
    key.documentation,
    schema.definitions.Rules.properties["invalid-argument-type"].description,
  );

  const value = await hover(text, text.indexOf("warn"));
  assert.equal(text.slice(value.range.start, value.range.end), '"warn"');
  assert.match(value.documentation, /warning severity/);
});

test("hover on an invalid version doesn't describe the first valid version", async () => {
  const text = 'environment.python-version = "3.99"';
  const result = await hover(text, text.indexOf("3.99"));
  assert.equal(
    result.documentation,
    schema.definitions.SupportedPythonVersion.description,
  );
});

test("hover skips whitespace and comments inside a table", async () => {
  const text = 'environment = {\n  # target\n  python-version = "3.14",\n}';
  assert.equal(await hover(text, text.indexOf("target")), null);
  assert.equal(await hover(text, text.indexOf(" = ")), null);
  assert.equal(
    (await hover(text, text.indexOf("python-version"))).documentation,
    schema.definitions.EnvironmentOptions.properties["python-version"]
      .description,
  );
});

test("keys can be dotted, quoted or inside an inline table", async () => {
  for (const prefix of [
    "environment.",
    '# 🐍\r\n["env\\u0069ronment"]\r\n',
    'environment = { python = "bin", ',
  ]) {
    const text = await accept(prefix + "python-v|", "python-version");
    assert.equal(text, prefix + "python-version");
  }

  const rule = "invalid-argument-type";
  for (const key of ["'invalid-arg|'", '"invalid-=ar|g"']) {
    const quote = key[0];
    const text = await accept(`[rules]\n${key} = "warn"`, rule);
    assert.equal(text, `[rules]\n${quote}${rule}${quote} = "warn"`);
  }
});

test("completion and validation support TOML 1.1 multiline inline tables", async () => {
  const prefix = 'environment = {\n  python-platform = "linux", # target\n  ';
  const key = await accept(prefix + "|", "python-version");
  const fixed = await accept(key + ' = "3.1|",\n}', '"3.14"');
  assert.equal(fixed, prefix + 'python-version = "3.14",\n}');
  assert.deepEqual(await validate(fixed), []);
  assert.equal(parseSettings(fixed).environment["python-version"], "3.14");
});

test("unfinished keys don't hide later settings from completion", async () => {
  const prefix = "[rules]\ninvalid-a";
  const text = prefix + '\ninvalid-argument-type = "warn"';
  const { items } = await complete(text, prefix.length);
  assert.ok(items.some(({ label }) => label === "invalid-assignment"));
  assert.ok(!items.some(({ label }) => label === "invalid-argument-type"));
});

test("completion respects token boundaries and skips comments", async () => {
  const line = '[rules]\r\nall = "wa|\r\n# keep';
  assert.equal(
    await accept(line, '"warn"'),
    '[rules]\r\nall = "warn"\r\n# keep',
  );
  const text = 'baseline = """\n[rules]\ninvalid-arg\n"""';
  assert.equal(await complete(text, text.indexOf('\n"""')), null);
  assert.equal(await complete("# comment", 9), null);
  assert.equal(await complete("rules = {}", "rules ".length), null);
});

test("array entries have separate sets of already configured keys", async () => {
  for (const sample of [
    '[[overrides]]\ninclude = ["*.py"]\n\n|[[overrides]]\nexclude = ["*.pyi"]\n|',
    'overrides = [{ include = ["*.py"], | }, { exclude = ["*.pyi"], | }]',
  ]) {
    const [first, between, rest] = sample.split("|");
    const text = first + between + rest;
    const labels = async (offset) =>
      (await complete(text, offset)).items
        .map((item) => item.label)
        .filter((key) => key === "include" || key === "exclude");
    assert.deepEqual(await labels(first.length), ["exclude"]);
    assert.deepEqual(await labels(first.length + between.length), ["include"]);
  }
});

test("table headers distinguish arrays of tables and resolve nested rules", async () => {
  assert.deepEqual(
    (await complete("[[", 2)).items.map(({ label }) => label),
    ["overrides"],
  );
  const prefix = "[[overrides]]\ninclude = ['*.py']\n";
  assert.equal(
    await accept(prefix + "[overrides.ru|]", "rules"),
    prefix + "[overrides.rules]",
  );
  assert.deepEqual(
    await markedText(prefix + '[overrides.rules]\nall = "bad"'),
    ['"bad"'],
  );
});

test("a literal $schema key cannot replace the playground schema", async () => {
  const text =
    '"$schema" = "https://example.invalid/other.json"\n[environment]\npython-version = "3.99"';
  assert.deepEqual((await markedText(text)).sort(), ['"$schema"', '"3.99"']);
  assert.equal(
    (await hover(text, text.indexOf("python-version"))).documentation,
    schema.definitions.EnvironmentOptions.properties["python-version"]
      .description,
  );
});

test("the WASM parser preserves integer and float types and TOML ranges", () => {
  const large = 2n ** 64n + 1n;
  const { root, errors } = parse(
    `a = [20, 20.0, inf, nan, ${large}, -${large}]`,
  );
  assert.deepEqual(errors, []);
  const [key, range, array] = root.value.entries[0];
  assert.equal(key, "a");
  assert.deepEqual(range, { start: 0, end: 1 });
  assert.deepEqual(
    array.value.map((n) => n.value),
    [20n, 20, Infinity, NaN, large, -large],
  );
  assert.deepEqual(array.value[2].range, { start: 15, end: 18 });
});

test("hover finds keys and values in interleaved dotted tables", async () => {
  const text =
    'rules.all = "warn"\nenvironment.python-version = "3.14"\nrules.invalid-argument-type = "error"';
  const key = await hover(text, text.indexOf("argument"));
  assert.equal(
    key.documentation,
    schema.definitions.Rules.properties["invalid-argument-type"].description,
  );
  const severity = await hover(text, text.indexOf("error"));
  assert.match(severity.documentation, /error severity/);
});

test("a missing span is distinct from an empty span after an assignment", async () => {
  const text = 'unknown = "📦"\n' + "x.".repeat(80) + "y = 1";
  const [error, schemaWarning] = await validate(text);
  assert.match(error.message, /recursion limit/);
  assert.equal(error.warning, false);
  assert.equal(error.range, undefined);
  // A file-wide error must not suppress a schema warning at offset zero.
  assert.equal(schemaWarning.warning, true);
  assert.deepEqual(schemaWarning.range, { start: 0, end: 7 });

  assert.deepEqual(parse("a = ").errors[0].range, { start: 4, end: 4 });
  assert.deepEqual(await markedText("environment.python-version = "), ["="]);
});

test("diagnostics retain their original UTF-16 ranges in arrays, inline tables and dotted keys", async () => {
  for (const [text, token] of [
    ['# 🐍\r\n[src]\r\ninclude = ["📦", false,]', "false"],
    ['environment = { python-version = "3.99" }', '"3.99"'],
    ['environment.pythn-version = "3.13"', "pythn-version"],
    ['[rules]\nall = "error"\nall = "ignore"', "all"],
  ]) {
    assert.deepEqual(await markedText(text), [token], text);
  }
});

test("invalid values in optional settings don't hide later schema warnings", async () => {
  for (const value of [
    "2025-12-31",
    "12:34:56",
    "nan",
    "-inf",
    "9223372036854775808",
  ]) {
    const text = `environment.python = ${value}\nrules.all = "wat"`;
    assert.deepEqual(parse(text).errors, []);
    assert.deepEqual(await markedText(text), [value, '"wat"']);
  }
});

test("dates and times are valid TOML but invalid string settings", async () => {
  for (const [value, kind] of [
    ["2025-12-31", "date"],
    ["12:34:56", "time"],
    ["2025-12-31T12:34:56", "date-time"],
    ["2025-12-31T12:34:56Z", "date-time"],
  ]) {
    const text = "baseline = " + value;
    const [, , node] = parse(text).root.value.entries[0];
    assert.deepEqual(node.value, { datetime: kind });
    assert.deepEqual(await validate(text), [
      {
        range: node.range,
        message: `Expected a string, found a TOML ${kind}.`,
        warning: true,
      },
    ]);
  }
  assert.deepEqual(await validate('baseline = "2025-12-31"'), []);
  const problems = await validate("baseline = 2025-02-31");
  assert.equal(problems.length, 1);
  assert.equal(problems[0].warning, false);
  assert.match(problems[0].message, /invalid date/);
});

test("a numeric type error still lists the valid enum choices", async () => {
  const problems = await validate("analysis.return-type-inference = 20.0");
  assert.ok(
    problems.some(({ message }) => message.includes('"never", "always"')),
  );
});

test("an unfinished number only reports the syntax error", async () => {
  for (const value of ["1e", "1."]) {
    const problems = await validate("environment.python = " + value);
    assert.equal(problems.length, 1);
    assert.equal(problems[0].warning, false);
    assert.match(problems[0].message, /expected digits/);
  }
});
