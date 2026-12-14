// Language guess from the pasted text: a few distinctive patterns, first match wins. Falls back to TypeScript.
const RULES: [string, RegExp][] = [
  ["json", /^\s*[[{][\s\S]*[\]}]\s*$/],
  ["diff", /^(diff --git|@@ .* @@|--- a\/|\+\+\+ b\/)/m],
  ["html", /^\s*(<!doctype html|<html|<div|<span|<p[ >]|<section|<head|<body|<main|<script|<template)/i],
  ["dockerfile", /^\s*FROM\s+\S+[\s\S]*\n\s*(RUN|COPY|CMD|ENTRYPOINT|WORKDIR)\s/],
  ["bash", /^(#!\/.*\b(ba|z)?sh\b|\s*(\$ |sudo |npm |npx |bun |yarn |pnpm |cargo |git |curl |brew |apt(-get)? |cd |mkdir |export [A-Z_]+=|echo ))/m],
  ["rust", /\b(fn \w+\s*[(<]|let mut |impl\b[\s\S]*\{|pub (fn|struct|enum)|use std::|println!\()/],
  ["go", /^(package \w+|func (\(\w+ \*?\w+\) )?\w+\(|import \(|\s*\w+ :?= .*\n.*:=)/m],
  ["python", /^(\s*def \w+\(.*\):|\s*class \w+(\(.*\))?:|from \w[\w.]* import |import \w+$|\s*elif .*:|\s*if __name__ ==)/m],
  ["sql", /^\s*(select\s[\s\S]+\sfrom|insert into|create (table|index)|update \w+ set|alter table|with \w+ as)/i],
  ["java", /\b(public|private) (static )?(class|void|final)\b|System\.out\.print/],
  ["csharp", /\b(namespace \w+|using System|Console\.WriteLine|public (async )?(Task|void|string|int)\b)/],
  ["php", /^<\?php|^(?!\s*(?:const|let|var)\b)\s*\$\w+\s*=\s*.*;/m],
  ["ruby", /^(\s*def \w+[\s\S]*\n\s*end\b|\s*puts |\s*require ['"]|\s*end$)/m],
  ["yaml", /^(\w[\w-]*:( .*)?\n)(\s+[\w-]+:( .*)?|\s*- .*)(\n|$)/],
  ["toml", /^\[[\w.-]+\]\s*\n\s*\w[\w-]*\s*=/m],
  ["css", /^\s*(?!return\b|else\b|do\b|try\b|finally\b)([.#]?[\w-]+(\s*[>+~,]\s*[.#]?[\w-]+)*)\s*\{[^}]*:[^}]*;?\s*\}?/m],
  ["tsx", /<\w+[^>]*>[\s\S]*<\/\w+>|return \(\s*\n?\s*</],
  ["typescript", /\b(interface \w+|type \w+\s*=|: (string|number|boolean|void|unknown)\b|as const|import type|enum \w+)/],
  ["javascript", /\b(const|let|var|function|=>|require\(|module\.exports|console\.log|import .* from|export (default|const|function))\b/],
  ["markdown", /^(#{1,6} \S|- \[[ x]\]|\* \S|```)/m],
];

export function detectLanguage(code: string): string {
  const text = code.trim();
  if (!text) return "typescript";
  for (const [id, re] of RULES) if (re.test(id === "json" ? text : code)) return id;
  return "typescript";
}

/** Trims blank lines at both ends and removes the indentation every line shares. */
export function tidy(code: string): string {
  const lines = code.replace(/\r\n?/g, "\n").replace(/\t/g, "  ").split("\n");
  while (lines.length && !lines[0]!.trim()) lines.shift();
  while (lines.length && !lines[lines.length - 1]!.trim()) lines.pop();
  // The first line often loses its indent when copied from an editor, so ignore it when the rest agree.
  // A line ending in ":" (Python, YAML) opens an indented body instead: its indent is real.
  const indent = (l: string) => l.length - l.trimStart().length;
  const body = lines.filter((l) => l.trim());
  const rest = body.slice(1);
  const first = body[0] !== undefined && indent(body[0]) === 0 && !body[0].trimEnd().endsWith(":") && rest.length > 0 && Math.min(...rest.map(indent)) > 0;
  const common = Math.min(...(first ? rest : body).map(indent), Infinity);
  if (!Number.isFinite(common) || common === 0) return lines.map((l) => l.trimEnd()).join("\n");
  return lines.map((l, i) => (first && i === 0 ? l : l.slice(Math.min(common, indent(l)))).trimEnd()).join("\n");
}
