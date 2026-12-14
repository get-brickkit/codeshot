// Contributors, read from GitHub once, when the site is built. Any failure gives an empty list, never a failed build.
import { execFile } from "node:child_process";
import { promisify } from "node:util";

export interface Contributor { login: string; url: string; avatar: string; n: number }
interface Raw { login: string; html_url: string; avatar_url: string; contributions: number; type: string }

const run = promisify(execFile);
const REPO = "get-brickkit/plaq";

async function viaGh(): Promise<Raw[]> {
	const { stdout } = await run("gh", ["api", `repos/${REPO}/contributors`, "--paginate"], { timeout: 20000, maxBuffer: 16 * 1024 * 1024 });
	// --paginate prints one JSON array for each page.
	return JSON.parse(stdout.replace(/\]\s*\[/g, ","));
}
async function viaFetch(): Promise<Raw[]> {
	const token = process.env.GITHUB_TOKEN ?? process.env.GH_TOKEN;
	const r = await fetch(`https://api.github.com/repos/${REPO}/contributors?per_page=100`, {
		headers: token ? { Authorization: `Bearer ${token}` } : {},
		signal: AbortSignal.timeout(15000),
	});
	if (!r.ok) throw new Error(String(r.status));
	return (await r.json()) as Raw[];
}

let cache: Promise<Contributor[]> | undefined;
export function contributors(): Promise<Contributor[]> {
	return (cache ??= (async () => {
		let raw: Raw[] = [];
		try {
			raw = await viaGh();
		} catch {
			try {
				raw = await viaFetch();
			} catch {
				raw = [];
			}
		}
		return raw.filter((c) => c.type !== "Bot").map((c) => ({ login: c.login, url: c.html_url, avatar: c.avatar_url, n: c.contributions }));
	})());
}
