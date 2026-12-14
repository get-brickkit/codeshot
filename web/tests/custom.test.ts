import { expect, test } from "bun:test";
import { check } from "../src/custom";

test("a theme file needs a string name, an object background and object syntax", () => {
	expect(check({ extends: "candy", name: 123 })).not.toBeNull();
	expect(check({ extends: "candy", background: "red" })).not.toBeNull();
	expect(check({ extends: "candy", syntax: "x" })).not.toBeNull();
	expect(check({ extends: "candy", syntax: { dark: "x" } })).not.toBeNull();
	expect(check({ extends: "candy", name: "Mine", background: { from: "#000", to: "#fff" } })).toBeNull();
});
