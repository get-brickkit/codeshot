import { expect, test } from "bun:test";
import { FONTS, parseRanges, render } from "./render";
import { THEMES, findTheme } from "./themes";

const PNG = [0x89, 0x50, 0x4e, 0x47];
const code = 'const a = 1;\nif (a === 1) console.log("ok");';

test("every theme renders a PNG in each mode it has", async () => {
  for (const theme of THEMES) {
    for (const dark of [true, false]) {
      const png = await render({ code, lang: "ts", theme, dark, title: "a.ts" });
      expect([...png.subarray(0, 4)]).toEqual(PNG);
    }
  }
}, 180_000);

test("every font renders", async () => {
  for (const font of FONTS) {
    const png = await render({ code, lang: "ts", theme: findTheme("brick")!, font, lineNumbers: true, highlight: new Set([2]) });
    expect([...png.subarray(0, 4)]).toEqual(PNG);
  }
}, 180_000);

test("parseRanges reads lists and ranges, refuses bad ones", () => {
  expect([...parseRanges("2,5-7")!]).toEqual([2, 5, 6, 7]);
  expect(parseRanges(undefined)).toBeUndefined();
  expect(() => parseRanges("0")).toThrow();
  expect(() => parseRanges("5-3")).toThrow();
  expect(() => parseRanges("x")).toThrow();
});
