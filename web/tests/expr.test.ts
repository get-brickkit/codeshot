// Run with `bun test` in web/. Pure modules only: the ones that read looks/*.json need Vite.
import { expect, test } from "bun:test";
import { evalTemplate, parseTemplate, toExpr } from "../src/plaq/expr";

const g = { w: 100, h: 50 } as Parameters<typeof evalTemplate>[1];

test("a template cannot close its attribute or open a tag", () => {
  const out = evalTemplate(parseTemplate('M0 0"/><image onerror="x"/>{1 + 1}'), g);
  expect(out).not.toMatch(/["<>]/);
  expect(out.endsWith("2")).toBe(true);
});

test("path data passes through unchanged", () => {
  expect(evalTemplate(parseTemplate("M{w} {h / 2}V0z"), g)).toBe("M100 25V0z");
});

test("sqrt takes one argument, as in the CLI", () => {
  expect(() => toExpr("sqrt(2, 3)")).toThrow("sqrt takes one argument");
  expect(() => toExpr("sqrt(4)")).not.toThrow();
});
