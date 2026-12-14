import { expect, test } from "bun:test";
import { detectLanguage, tidy } from "../src/plaq/detect";
import { maskSecrets } from "../src/plaq/mask";

test("tidy keeps the nesting of an indented body under an unindented opener", () => {
  expect(tidy("def f():\n    return 1\n")).toBe("def f():\n    return 1");
  expect(tidy("key:\n  a: 1\n  b: 2")).toBe("key:\n  a: 1\n  b: 2");
  expect(tidy("if (x) {\n  y();\n}")).toBe("if (x) {\n  y();\n}");
});
test("tidy still recovers a first line that lost its indent", () => {
  expect(tidy("a();\n    b();\n    c();")).toBe("a();\nb();\nc();");
});

test("identifiers are not secrets", () => {
  for (const c of ["const token = createAuthenticationProvider;", "auth: createAuthenticationProvider(opts)", "authToken = getAuthenticationToken()"]) {
    expect(maskSecrets(c)).toBe(c);
  }
  expect(maskSecrets('const apiKey = "abcdef0123456789abcdef"')).toContain("•");
  expect(maskSecrets("API_KEY=abcdef0123456789abcdef")).toContain("•");
});
test("masking a key block keeps its line count", () => {
  const pem = "a\n-----BEGIN RSA PRIVATE KEY-----\nMIIabc\nMIIdef\n-----END RSA PRIVATE KEY-----\nz";
  expect(maskSecrets(pem).split("\n").length).toBe(pem.split("\n").length);
});

test("$-prefixed JavaScript is not PHP", () => {
  expect(detectLanguage("const $el = document.querySelector(x);")).not.toBe("php");
  expect(detectLanguage("$a = 1;\n$b = $a + 2;")).toBe("php");
});
