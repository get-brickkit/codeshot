// Secret masking: common key and token shapes, drawn as bullets.
const PATTERNS: RegExp[] = [
  /\b(?:sk|pk|rk)_(?:live|test)_[A-Za-z0-9]{8,}/g,
  /\bsk-(?:ant-|proj-)?[A-Za-z0-9_-]{20,}/g,
  /\bgh[pousr]_[A-Za-z0-9]{20,}/g,
  /\bgithub_pat_[A-Za-z0-9_]{20,}/g,
  /\b(?:AKIA|ASIA)[A-Z0-9]{16}\b/g,
  /\bxox[abprs]-[A-Za-z0-9-]{10,}/g,
  /\beyJ[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}/g,
  /\bAIza[A-Za-z0-9_-]{30,}/g,
  /-----BEGIN [A-Z ]*PRIVATE KEY-----[\s\S]*?-----END [A-Z ]*PRIVATE KEY-----/g,
];
// A long hex or base64 value after key, secret, token, password or auth: a quoted string, or a bare value with a digit in it
// (so `token = createAuthenticationProvider` stays code).
const ASSIGNED = /((?:api[_-]?key|secret|token|passw(?:or)?d|auth)\w*["']?\s*[:=]\s*(?:["']|(?=[A-Za-z+/_=-]*\d)))([A-Za-z0-9+/_=-]{16,})/gi;

// One run of bullets per line, so a masked key block keeps its line count.
const bullets = (s: string) => s.split("\n").map((l) => "•".repeat(Math.min(l.length, 12))).join("\n");

export function maskSecrets(code: string): string {
  let out = code.replace(ASSIGNED, (_, pre: string, value: string) => pre + bullets(value));
  for (const re of PATTERNS) out = out.replace(re, bullets);
  return out;
}
export const hasSecrets = (code: string) => maskSecrets(code) !== code;
