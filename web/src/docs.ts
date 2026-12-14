// The docs page: a copy button on code blocks and a table of contents that follows the scroll.
import "./style.css";
import "./pages.css";

for (const pre of document.querySelectorAll<HTMLPreElement>(".prose pre")) {
  const b = Object.assign(document.createElement("button"), { type: "button", className: "copy", textContent: "Copy", ariaLabel: "Copy the code" });
  b.onclick = () =>
    navigator.clipboard.writeText(pre.querySelector("code")?.textContent ?? "").then(() => {
      b.textContent = "Copied";
      setTimeout(() => (b.textContent = "Copy"), 1400);
    });
  pre.append(b);
}

const links = new Map([...document.querySelectorAll<HTMLAnchorElement>(".toc a")].map((a) => [a.getAttribute("href")!.slice(1), a]));
const heads = [...document.querySelectorAll<HTMLElement>(".prose h1[id], .prose h2[id]")];
let current = "";
const spy = () => {
  // The last heading above a line a third of the way down the window.
  const line = window.innerHeight / 3;
  const h = [...heads].reverse().find((e) => e.getBoundingClientRect().top <= line) ?? heads[0];
  if (!h || h.id === current) return;
  current = h.id;
  for (const [id, a] of links) a.toggleAttribute("aria-current", id === h.id);
  links.get(h.id)?.scrollIntoView({ block: "nearest" });
};
addEventListener("scroll", spy, { passive: true });
addEventListener("hashchange", spy);
spy();
