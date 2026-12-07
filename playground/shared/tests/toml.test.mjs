import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { initSync, parse } from "toml_wasm";
import schema from "../../../ty.schema.json" with { type: "json" };
import { configure, validate } from "../src/toml.ts";

// Node can't fetch a file: URL. Use the same wasm-pack output as the worker.
initSync({
  module: readFileSync(
    new URL("../toml_wasm/toml_wasm_bg.wasm", import.meta.url),
  ),
});
await configure(schema);

async function markedText(text) {
  return (await validate(text)).map(({ range }) =>
    text.slice(range.start, range.end),
  );
}

test("a literal $schema key cannot replace the playground schema", async () => {
  const text =
    '"$schema" = "https://example.invalid/other.json"\n[environment]\npython-version = "3.99"';
  assert.deepEqual((await markedText(text)).sort(), ['"$schema"', '"3.99"']);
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
