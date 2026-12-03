#!/usr/bin/env node
// The words a person reads outside the advanced administration (ADR-229,
// docs/REDACTION_INTERFACE.md): no technical jargon. Each .ts and .tsx file
// of the interface is read by the TypeScript compiler, and only what may be
// shown is checked: the text between JSX tags, the strings given to JSX
// attributes (but those that name a class, an address or an identifier),
// and any other string or template that reads as a sentence (a space in it).
// Comments, imports, identifiers and code never count. An exception names
// its file and its words, and says why; one that matches nothing fails, so
// that none outlives its reason.
//
//   node scripts/check-wording.mjs        exits 1 and lists what it found

import { readdirSync, readFileSync, statSync } from 'node:fs';
import { dirname, join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';
import ts from 'typescript';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const SCANNED = ['app', 'components', 'lib'];

/** Generated code and the tests' own files. */
const SKIPPED = ['lib/api/contract.ts', 'lib/admin-sections.ts'];

/** The tables of labels: each value is shown, even a single word. */
const LABELS = 'lib/labels.ts';

/** The words that are jargon to a person who is no specialist. */
const FORBIDDEN = [
  /\bruns?\b/i,
  /\bwebhooks?\b/i,
  /\btokens?\b/i,
  /\bprompts?\b/i,
  /\bLLM\b/,
  /\bpayloads?\b/i,
  /\bendpoints?\b/i,
  /\bagents?\b/i,
  /droits du moment/i,
];

/**
 * Words that stay, each where it is, and why. `file` is relative to the web
 * package, `text` a part of the very text that holds the word.
 */
const EXCEPTIONS = [
  {
    file: 'components/admin/connectors/slack-gateway-form.tsx',
    text: '« Bot User OAuth Token »',
    reason: 'the name of the field the administrator copies in Slack’s own console',
  },
];

/** Object keys whose value is shown, even a single word (`{ label: 'Lecture' }`). */
const SHOWN_KEYS = new Set(['label', 'title', 'description', 'placeholder', 'message', 'text']);

/** JSX attributes whose value is never read by a person. */
const NOT_SHOWN = new Set([
  // An address of the API (`<BearerTokens path="/admin/scim/tokens">`).
  'path',
  'className',
  'href',
  'src',
  'id',
  'key',
  'type',
  'name',
  'role',
  'htmlFor',
  'method',
  'target',
  'rel',
  'autoComplete',
  'inputMode',
  'pattern',
  'tone',
  'variant',
  'size',
  'aria-labelledby',
  'aria-describedby',
  'aria-controls',
  'aria-live',
  'aria-current',
  'aria-hidden',
  'data-testid',
]);

function files(dir) {
  return readdirSync(dir).flatMap((entry) => {
    const path = join(dir, entry);
    if (statSync(path).isDirectory()) return files(path);
    return /\.tsx?$/.test(entry) ? [path] : [];
  });
}

/** The pieces of `node` a person may read: JSX text, attribute values, sentences. */
function shown(source) {
  const texts = [];
  const add = (node, text) => {
    const trimmed = text.replace(/\s+/g, ' ').trim();
    if (trimmed)
      texts.push({
        text: trimmed,
        line: source.getLineAndCharacterOfPosition(node.getStart()).line + 1,
      });
  };
  const isClassList = (node) => {
    const call = node.parent;
    return (
      ts.isCallExpression(call) && ts.isIdentifier(call.expression) && call.expression.text === 'cx'
    );
  };
  // A word shown as is: `{'…'}`, or one branch of a choice made in the markup.
  const inExpression = (node) => {
    let at = node.parent;
    while (
      ts.isConditionalExpression(at) ||
      ts.isParenthesizedExpression(at) ||
      (ts.isBinaryExpression(at) &&
        [
          ts.SyntaxKind.AmpersandAmpersandToken,
          ts.SyntaxKind.BarBarToken,
          ts.SyntaxKind.QuestionQuestionToken,
        ].includes(at.operatorToken.kind))
    )
      at = at.parent;
    return ts.isJsxExpression(at);
  };
  // The values of the labels' tables, every one of them shown somewhere.
  const labelTable = source.fileName === LABELS;
  const visit = (node) => {
    if (ts.isImportDeclaration(node) || ts.isExportDeclaration(node)) return;
    if (ts.isJsxText(node)) {
      add(node, node.getText(source));
    } else if (ts.isJsxAttribute(node)) {
      const name = node.name.getText(source);
      if (NOT_SHOWN.has(name)) return;
    } else if (ts.isStringLiteral(node) || ts.isNoSubstitutionTemplateLiteral(node)) {
      const inAttribute = ts.isJsxAttribute(node.parent);
      const labelled =
        ts.isPropertyAssignment(node.parent) &&
        node.parent.initializer === node &&
        SHOWN_KEYS.has(node.parent.name.getText(source));
      const sentence = node.text.includes(' ');
      const tabled =
        labelTable && ts.isPropertyAssignment(node.parent) && node.parent.initializer === node;
      if (
        (inAttribute || labelled || sentence || tabled || inExpression(node)) &&
        !isClassList(node)
      )
        add(node, node.text);
    } else if (ts.isTemplateExpression(node)) {
      // What it writes around its values; an address or a path has no space.
      const parts = [node.head.text, ...node.templateSpans.map((span) => span.literal.text)];
      if (parts.some((part) => part.includes(' '))) add(node, parts.join('…'));
    }
    ts.forEachChild(node, visit);
  };
  visit(source);
  return texts;
}

const found = [];
const used = new Set();
for (const path of SCANNED.flatMap((dir) => files(join(ROOT, dir)))) {
  const file = relative(ROOT, path);
  if (SKIPPED.some((skip) => file.startsWith(skip))) continue;
  const source = ts.createSourceFile(
    file,
    readFileSync(path, 'utf8'),
    ts.ScriptTarget.Latest,
    true,
  );
  for (const { text, line } of shown(source)) {
    const word = FORBIDDEN.find((pattern) => pattern.test(text));
    if (!word) continue;
    const excused = EXCEPTIONS.findIndex((e) => e.file === file && text.includes(e.text));
    if (excused >= 0) {
      used.add(excused);
      continue;
    }
    found.push(`${file}:${line}: « ${text} » (${word.source})`);
  }
}
const stale = EXCEPTIONS.filter((_, index) => !used.has(index)).map(
  (e) => `exception sans objet : ${e.file} « ${e.text} »`,
);

if (found.length + stale.length > 0) {
  console.error('Jargon dans un texte visible (docs/REDACTION_INTERFACE.md) :');
  for (const line of [...found, ...stale]) console.error(`  ${line}`);
  process.exit(1);
}
process.stdout.write('Vocabulaire de l’interface : aucun terme interdit.\n');
