/**
 * For schema validation and hovers, we translate the parsed TOML into a
 * JSON AST that VS Code's JSON language service can use directly.
 *
 * For example, the dotted key in `rules.all = "wat"` creates nested objects
 * like those in `{"rules":{"all":"wat"}}`. The string node keeps its TOML
 * range `12..17`, so Monaco underlines `"wat"` without remapping offsets.
 *
 * An unfinished assignment like `rules.all =` may be missing from the tree.
 * To suggest values, we use the path at the cursor to build just the JSON
 * prefix `{"rules":{"all":`.
 */
import init, {
  completionContext,
  parse,
  type TomlNode,
  type Span,
} from "toml_wasm";
import {
  type ASTNode,
  getLanguageService,
  type JSONSchema,
  type MatchingSchema,
} from "vscode-json-languageservice";
import { TextDocument } from "vscode-languageserver-textdocument";
import { DiagnosticSeverity } from "vscode-languageserver-types";

const service = getLanguageService({});
const schemaUri = "inmemory://playground/settings.schema.json";
let settingsSchema: JSONSchema;

export async function configure(schema: JSONSchema) {
  cached = undefined;
  settingsSchema = { ...schema, id: schemaUri };
  service.configure({
    schemas: [
      { uri: schemaUri, fileMatch: ["settings.json"], schema: settingsSchema },
    ],
  });
  await init();
}

function schemaDocument(text: string, root?: ASTNode) {
  // The JSON service treats a root `$schema` key as a schema override.
  // In TOML it's an ordinary setting. Keep using the playground schema.
  const schema =
    root?.type === "object" &&
    root.properties.some(({ keyNode }) => keyNode.value === "$schema")
      ? settingsSchema
      : undefined;
  const doc = TextDocument.create("inmemory:///settings.json", "json", 1, text);
  const ast = root
    ? service.newJSONDocument(root)
    : service.parseJSONDocument(doc);
  let matches: PromiseLike<MatchingSchema[]> | undefined;
  function matchingSchemas() {
    return (matches ??= service.getMatchingSchemas(doc, ast, schema));
  }
  async function schemaFor(
    node: ASTNode | undefined,
    field: "properties" | "description",
  ) {
    // For an invalid value the service can return every branch of a oneOf.
    return (await matchingSchemas()).find(
      (m) =>
        m.node === node &&
        m.schema[field] &&
        (m.schema.const === undefined || m.schema.const === node.value),
    )?.schema;
  }
  return { doc, ast, schema, schemaFor, matchingSchemas };
}

function location(span: Span) {
  return { offset: span.start, length: span.end - span.start };
}

function tomlDocument(text: string) {
  const { root, errors } = parse(text);
  const tokens: ASTNode[] = [];
  const dates = new Map<number, { range: Span; kind: string }>();

  // Recovery can synthesize a value for an unfinished token like `1e`.
  // The parser's error may point just past the last character.
  function hasError(range: Span) {
    return errors.some(
      ({ range: error }) =>
        error && error.start >= range.start && error.start <= range.end,
    );
  }

  function register<T extends ASTNode>(node: T): T {
    if (node.children) {
      // VS Code's JSON tree links children back to their parent. In
      // `all = "warn"`, both `all` and `"warn"` point to the same property.
      for (const child of node.children) Object.assign(child, { parent: node });
    } else {
      tokens.push(node);
    }
    return node;
  }

  function build({ value, range }: TomlNode): ASTNode {
    const span = location(range);
    switch (typeof value) {
      case "string":
        return register({ ...span, type: "string", value });
      case "boolean":
        return register({ ...span, type: "boolean", value });
      case "number":
      case "bigint":
        return register({
          ...span,
          type: "number",
          value: Number(value),
          isInteger: typeof value === "bigint",
        });
    }
    if (Array.isArray(value)) {
      const items = value.map(build);
      return register({ ...span, type: "array", items, children: items });
    }
    if ("error" in value || "datetime" in value) {
      // JSON has no date or time nodes. A null placeholder keeps required
      // keys present and preserves the positions of later array elements.
      if (!hasError(range)) {
        if ("datetime" in value) {
          dates.set(range.start, { range, kind: value.datetime });
        } else {
          errors.push({ range, message: value.error });
        }
      }
      return register({ ...span, type: "null", value: null });
    }
    const properties = value.entries.map(([key, keyRange, child]) => {
      const keySpan = location(keyRange);
      const keyNode = register({ ...keySpan, type: "string", value: key });
      const valueNode = build(child);
      return register({
        ...keySpan,
        type: "property",
        keyNode,
        valueNode,
        children: [keyNode, valueNode],
      });
    });
    return register({
      ...span,
      type: "object",
      properties,
      children: properties,
    });
  }
  return {
    text,
    tokens,
    dates,
    errors,
    hasError,
    ...schemaDocument(text, build(root)),
  };
}

let cached: ReturnType<typeof tomlDocument> | undefined;
function load(text: string) {
  if (cached?.text !== text) cached = tomlDocument(text);
  return cached;
}

export async function hover(text: string, offset: number) {
  const { tokens, schemaFor } = load(text);
  // A TOML table's entries can be spread across the file. Only individual
  // keys and scalar values have reliable, non-overlapping ranges.
  let node = tokens.find(
    (n) => n.offset <= offset && offset < n.offset + n.length,
  );
  if (!node) return null;
  const range = { start: node.offset, end: node.offset + node.length };
  // On a key, prefer the setting's description over the selected enum value.
  if (node.parent?.type === "property" && node.parent.keyNode === node) {
    const table = await schemaFor(node.parent.parent, "properties");
    const setting = table?.properties?.[node.value];
    if (typeof setting === "object" && setting.description) {
      return { range, documentation: setting.description };
    }
    node = node.parent.valueNode;
  }
  const schema = await schemaFor(node, "description");
  if (!schema) return null;
  const documentation = [schema.title, schema.description]
    .filter(Boolean)
    .join("\n\n");
  return { range, documentation };
}

// An optional setting like Ruff's line-length matches the null branch of
// integer | null. Look through the resolved schema for its TOML type.
function schemaTypes(schema: JSONSchema | boolean): string[] {
  if (typeof schema === "boolean") return [];
  if (schema.type)
    return Array.isArray(schema.type) ? schema.type : [schema.type];
  return (schema.anyOf ?? schema.oneOf ?? schema.allOf ?? []).flatMap(
    schemaTypes,
  );
}

function dateMessage(kind: string, types: Set<string>) {
  types.delete("null");
  if (types.size !== 1) return `This setting does not accept a TOML ${kind}.`;
  const [type] = types;
  const expected = type === "object" ? "table" : type;
  const article = expected === "array" || expected === "integer" ? "an" : "a";
  return `Expected ${article} ${expected}, found a TOML ${kind}.`;
}

export async function validate(text: string) {
  const { errors, hasError, doc, ast, schema, tokens, dates, matchingSchemas } =
    load(text);
  const diagnostics = errors.map(({ message, range }) => {
    // A missing value has an empty span after the '='. Underline the
    // preceding token instead of the first word on the following line.
    if (range && range.start === range.end) {
      const end = text.slice(0, range.start).trimEnd().length;
      range = { start: Math.max(0, end - 1), end };
    }
    return { message, range, warning: false };
  });

  if (dates.size) {
    const types = new Map<number, Set<string>>();
    for (const { node, schema } of await matchingSchemas()) {
      if (node.type !== "null" || !dates.has(node.offset)) continue;
      const expected = types.get(node.offset) ?? new Set<string>();
      for (const type of schemaTypes(schema)) expected.add(type);
      types.set(node.offset, expected);
    }
    for (const { range, kind } of dates.values()) {
      const message = dateMessage(kind, types.get(range.start) ?? new Set());
      diagnostics.push({ range, message, warning: true });
    }
  }

  const schemaDiagnostics = await service.doValidation(
    doc,
    ast,
    undefined,
    schema,
  );

  const reported = new Set<number>();
  for (const problem of schemaDiagnostics) {
    const { code, severity, message } = problem;
    const range = {
      start: doc.offsetAt(problem.range.start),
      end: doc.offsetAt(problem.range.end),
    };
    if (range.start === range.end || hasError(range)) continue;
    // The date warning already explains the mismatch at this placeholder.
    if (dates.has(range.start)) continue;
    // For `line-length = inf` VS Code reports both a type and a bounds
    // error. Keep the first, plus specific diagnostics like enum suggestions.
    if (code === undefined && reported.has(range.start)) {
      const token = tokens.find((t) => t.offset === range.start);
      if (token?.type === "number") continue;
    }
    reported.add(range.start);
    diagnostics.push({
      range,
      message: typeof message === "string" ? message : message.value,
      warning: severity === DiagnosticSeverity.Warning,
    });
  }
  return diagnostics;
}

function isTable(schema: JSONSchema | boolean, array: boolean): boolean {
  if (typeof schema === "boolean") return false;
  if (schema.anyOf) return schema.anyOf.some((s) => isTable(s, array));
  const types = Array.isArray(schema.type) ? schema.type : [schema.type];
  if (!array) return types.includes("object");
  return (
    types.includes("array") &&
    schema.items != null &&
    !Array.isArray(schema.items) &&
    isTable(schema.items, false)
  );
}

/**
 * Add schema suggestions to the syntactic context from `completionContext`.
 * For `rules.all =|  'w'`, the schema suggests `"warn"`. Applying the spacing
 * and quote style from Rust gives `rules.all =  'warn'`.
 */
export async function complete(text: string, offset: number) {
  const context = completionContext(text, offset);
  if (!context) return null;

  const { path, kind, existing, range, prefix, quote, suffix } = context;
  let jsonPrefix = "";
  for (const [key, array] of path) {
    jsonPrefix += "{" + JSON.stringify(key) + ":";
    if (array) jsonPrefix += "[";
  }
  if (kind !== "value") jsonPrefix += "{";
  const { doc, ast, schemaFor } = schemaDocument(jsonPrefix);
  const items = [];
  function suggestion(
    label: string,
    insertText: string,
    documentation?: string | { value: string },
    deprecated?: boolean,
  ) {
    const value =
      typeof documentation === "string" ? documentation : documentation?.value;
    return {
      label,
      insertText: prefix + insertText + suffix,
      documentation: value ? { value } : undefined,
      deprecated,
    };
  }

  if (kind === "value") {
    const result = await service.doComplete(
      doc,
      doc.positionAt(jsonPrefix.length),
      ast,
    );
    for (const { label, documentation } of result?.items ?? []) {
      // JSON null and object snippets don't have a TOML spelling.
      if (!label.startsWith('"') && label !== "true" && label !== "false") {
        continue;
      }
      // Only replace JSON string delimiters when no escaping is needed.
      const value =
        quote && !label.includes(quote) && !label.includes("\\")
          ? label.replaceAll('"', quote)
          : label;
      items.push(suggestion(label, value, documentation));
    }
  } else {
    const node = ast.getNodeFromOffset(jsonPrefix.length, true);
    const options = (await schemaFor(node, "properties"))?.properties;
    const configured = new Set(existing);
    for (const [label, schema] of Object.entries(options ?? {})) {
      if (kind !== "arrayTable" && configured.has(label)) continue;
      if (kind !== "key" && !isTable(schema, kind === "arrayTable")) continue;
      const property = typeof schema === "object" ? schema : undefined;
      items.push(
        suggestion(
          label,
          quote + label + quote,
          property?.description,
          property?.deprecated,
        ),
      );
    }
  }
  return { range, isValue: kind === "value", items };
}
