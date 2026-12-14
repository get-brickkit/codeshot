// The docs pages' small script: a copy button on code blocks, and a table of contents that follows the scroll.
// It runs on every page load, because the client router swaps the page without a reload.
function init() {
	for (const pre of document.querySelectorAll<HTMLPreElement>(".prose pre")) {
		if (pre.querySelector(".copy")) continue;
		const b = Object.assign(document.createElement("button"), { type: "button", className: "copy", textContent: "Copy", ariaLabel: "Copy the code" });
		b.onclick = () =>
			navigator.clipboard.writeText(pre.querySelector("code")?.textContent ?? "").then(() => {
				b.textContent = "Copied";
				setTimeout(() => (b.textContent = "Copy"), 1400);
			});
		pre.append(b);
	}
	const links = new Map([...document.querySelectorAll<HTMLAnchorElement>(".toc-sections a")].map((a) => [a.getAttribute("href")!.slice(1), a]));
	const heads = [...links.keys()].map((id) => document.getElementById(id)).filter((e): e is HTMLElement => !!e);
	if (!heads.length) return;
	let current = "";
	const spy = () => {
		// The last heading above a line a third of the way down the window.
		const line = window.innerHeight / 3;
		const h = [...heads].reverse().find((e) => e.getBoundingClientRect().top <= line) ?? heads[0]!;
		if (h.id === current) return;
		current = h.id;
		for (const [id, a] of links) a.toggleAttribute("aria-current", id === h.id);
	};
	addEventListener("scroll", spy, { passive: true });
	document.addEventListener("astro:before-swap", () => removeEventListener("scroll", spy), { once: true });
	spy();
}
document.addEventListener("astro:page-load", init);
