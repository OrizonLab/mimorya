/** Tells a spreadsheet the file is in UTF-8. */
const BYTE_ORDER_MARK = '﻿';

/** A spreadsheet reads a cell opening with one of these as a formula. */
const FORMULA_START = /^[=+\-@\t\r]/;

/**
 * Rows as a CSV file a spreadsheet opens (ADR-218): separated by
 * semicolons, in UTF-8 with its byte order mark, each cell quoted. A cell a
 * spreadsheet would read as a formula (a name, should it begin so) is kept
 * as text: a defence in depth, the platform's own texts never beginning so.
 */
export function csvText(rows: string[][]): string {
  const lines = rows.map((row) => row.map(cell).join(';'));
  return `${BYTE_ORDER_MARK}${lines.join('\r\n')}\r\n`;
}

function cell(value: string): string {
  const text = FORMULA_START.test(value) ? `'${value}` : value;
  return `"${text.replaceAll('"', '""')}"`;
}
