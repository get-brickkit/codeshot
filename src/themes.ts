import raysoThemes from "./rayso-themes.json";

export type Syntax = Record<string, string>;
export type Theme = {
  id: string;
  name: string;
  background: { from: string; to: string };
  font?: string;
  partner?: boolean;
  lineNumbers?: boolean;
  syntax: { light?: Syntax; dark?: Syntax };
  /** Mode when neither --dark nor --light is given. ray.so defaults to dark. */
  prefers?: "light" | "dark";
  /** Draw the Brick logo and brickkit.dev on the background. */
  watermark?: boolean;
};

const syntax = (s: {
  foreground: string; keyword: string; string: string; function: string; constant: string;
  number: string; property: string; parameter: string; comment: string; punctuation: string;
}): Syntax => ({
  "--ray-foreground": s.foreground,
  "--ray-token-keyword": s.keyword,
  "--ray-token-string": s.string,
  "--ray-token-string-expression": s.string,
  "--ray-token-function": s.function,
  "--ray-token-constant": s.constant,
  "--ray-token-number": s.number,
  "--ray-token-property": s.property,
  "--ray-token-object-literal": s.property,
  "--ray-token-parameter": s.parameter,
  "--ray-token-comment": s.comment,
  "--ray-token-punctuation": s.punctuation,
  "--ray-token-link": s.keyword,
  "--ray-token-diff-deleted": "#E5484D",
  "--ray-token-diff-inserted": "#7FA36B",
});

// Brick brand: near-black #171716, cream #F5F5F3, brick orange #DA916E / #B45335 (www/public/brand).
const brickDark = syntax({
  foreground: "#F3F3EE", keyword: "#E0896A", string: "#B5CC98", function: "#F2C49B",
  constant: "#DEAB85", number: "#E8B86D", property: "#D9D4C7", parameter: "#F3F3EE",
  comment: "#6E6C63", punctuation: "#8F8B80",
});
const brickLight = syntax({
  foreground: "#171716", keyword: "#B45335", string: "#4F7A3A", function: "#8A4A1F",
  constant: "#9C5B2E", number: "#A6651B", property: "#4A473F", parameter: "#171716",
  comment: "#9A968B", punctuation: "#77736A",
});

export const BRAND_THEMES: Theme[] = [
  { id: "brick", name: "Brick", background: { from: "#B45335", to: "#DA916E" }, font: "geist-mono", watermark: true, syntax: { dark: brickDark, light: brickLight } },
  { id: "brick-ink", name: "Brick Ink", background: { from: "#262624", to: "#171716" }, font: "geist-mono", watermark: true, syntax: { dark: brickDark, light: brickLight } },
  { id: "brick-paper", name: "Brick Paper", background: { from: "#F5F5F3", to: "#E6E4DE" }, font: "geist-mono", watermark: true, prefers: "light", syntax: { light: brickLight, dark: brickDark } },
];

export const THEMES: Theme[] = [...BRAND_THEMES, ...(raysoThemes as Theme[])];

export const findTheme = (id: string) => THEMES.find((t) => t.id === id.toLowerCase());
