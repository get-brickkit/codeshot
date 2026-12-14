import "@ui-sdk/web/select";

export type Item = { value: string; label: string };
export type Group = { label?: string; items: Item[] };

const CHEVRON = `<svg class="select-chevron" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m6 9 6 6 6-6"/></svg>`;
const CHECK = `<svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20 6 9 17l-5-5"/></svg>`;
const esc = (s: string) => s.replace(/[&<>"]/g, (c) => `&#${c.charCodeAt(0)};`);

const item = (i: Item) =>
  `<ui-select-item class="select-item" value="${esc(i.value)}" label="${esc(i.label)}"><ui-select-item-text>${esc(i.label)}</ui-select-item-text><ui-select-item-indicator class="select-check">${CHECK}</ui-select-item-indicator></ui-select-item>`;

const group = (g: Group, n: number) =>
  (n ? `<ui-select-separator class="select-separator"></ui-select-separator>` : "") +
  (g.label
    ? `<ui-select-group><ui-select-group-label class="select-group-label">${esc(g.label)}</ui-select-group-label>${g.items.map(item).join("")}</ui-select-group>`
    : g.items.map(item).join(""));

type UiSelect = HTMLElement & { value: string | null };

/** A shadcn-style select from UI SDK's `ui-select` parts, mounted into `slot`. */
export function mountSelect(slot: HTMLElement, label: string, groups: Group[], onChange: (value: string) => void) {
  slot.innerHTML = `<ui-select><ui-select-trigger><button type="button" class="select-trigger" aria-label="${esc(label)}"><ui-select-value class="select-value"></ui-select-value>${CHEVRON}</button></ui-select-trigger><ui-select-content class="select-content">${groups.map(group).join("")}</ui-select-content></ui-select>`;
  const select = slot.querySelector("ui-select") as UiSelect;
  select.addEventListener("valuechange", (e) => {
    const value = (e as CustomEvent<{ value: string | null }>).detail.value;
    if (value !== null) onChange(value);
  });
  return {
    get value() {
      return select.value ?? "";
    },
    set value(v: string) {
      if (select.value !== v) select.value = v;
    },
  };
}
