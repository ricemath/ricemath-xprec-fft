import { readFileSync } from "node:fs";

/** One row of `tests/fixtures/values.tsv`. */
export interface FixtureRow {
  readonly function: string;
  readonly args: string[];
  readonly error: string;
  readonly value: string;
  readonly scale: string;
}

/** Reads the fixture file: `#` lines and the header are skipped, fields are split by tabs. */
export function readFixtures(): FixtureRow[] {
  const text = readFileSync(new URL("../../../tests/fixtures/values.tsv", import.meta.url), "utf8");
  const rows: FixtureRow[] = [];
  for (const line of text.split("\n")) {
    if (line === "" || line.startsWith("#")) {
      continue;
    }
    const c = line.split("\t");
    if (c[0] === "function") {
      continue;
    }
    rows.push({
      function: c[0] ?? "",
      args: (c[1] ?? "").split(";"),
      error: c[2] ?? "",
      value: c[3] ?? "",
      scale: c[4] ?? "",
    });
  }
  return rows;
}

/** The numbers of a comma list. An empty text gives no numbers. */
export function numbers(text: string): number[] {
  return text === "" ? [] : text.split(",").map(Number);
}

/** A list of numbers as a range with one column. */
export function asRange(values: readonly number[]): number[][] {
  return values.map((v) => [v]);
}
