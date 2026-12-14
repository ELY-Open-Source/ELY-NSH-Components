// The INDEX menu: a three-level cascade with open and close delays and a safe triangle on desktop, a drill-down sheet on phones.
import { T2, T3, T4, copy, data, fine, galleryUrl, lockScroll, pad, stepper, theme } from "./core.js";

const OPEN_DELAY = T2, CLOSE_DELAY = T2 * 2;
const narrow = matchMedia("(max-width: 767px)");
const phone = () => narrow.matches || !fine.matches;
let catalog = null;

const el = (tag, className, text) => {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
};

// Stepped clip-path wipes run on the main thread so hit-testing follows the visible part (a composited animation would not).
const CLIPS = {
  drop: (p) => `inset(0 0 ${100 - p * 100}% 0)`,
  lift: (p) => `inset(0 0 ${p * 100}% 0)`,
  right: (p) => `inset(0 ${100 - p * 100}% 0 0)`,
  left: (p) => `inset(0 0 0 ${100 - p * 100}%)`,
};
function wipe(node, kind, steps, ms, done) {
  node._wipe?.();
  node.style.clipPath = CLIPS[kind](0);
  node._wipe = stepper(steps, ms / steps, (p) => {
    node.style.clipPath = p < 1 || kind === "lift" ? CLIPS[kind](p) : "";
    if (p >= 1) done?.();
  });
}
function unwipe(node) {
  node._wipe?.();
  node.style.clipPath = "";
}

// ---------- the catalog as rows: domains, a domain's subcategories, a subcategory's components.
function rows(path) {
  if (!path.length) return catalog.domains.map((d) => ({ label: copy("domain." + d.key), count: d.count }));
  const domain = catalog.domains[path[0]];
  if (path.length === 1) return domain.groups.map(([, count], n) => ({ label: copy(`group.${domain.key}.${n + 1}`), count }));
  const [first, count] = domain.groups[path[1]];
  return Array.from({ length: count }, (_, k) => ({ number: first + k, name: catalog.names[first + k - 1] }));
}
function fillRow(item, row) {
  if (row.number) {
    item.href = galleryUrl(row.number);
    item.dataset.find = row.name.toUpperCase();
    item.dataset.no = pad(row.number, 4);
    item.append(el("span", "menu-no", pad(row.number, 4)), el("span", "menu-label", row.name));
  } else {
    item.dataset.find = row.label;
    item.append(el("span", "menu-label", row.label), el("span", "menu-count", String(row.count)));
  }
  return item;
}

// ---------- type-ahead: letters typed within half a second find the next item that starts with them; a repeated letter cycles.
let typed = "", typedAt = 0;
function seek(items, from, key) {
  const now = performance.now();
  typed = now - typedAt > T4 ? key.toUpperCase() : typed + key.toUpperCase();
  typedAt = now;
  const same = [...typed].every((c) => c === typed[0]), text = same ? typed[0] : typed;
  const start = same ? from + 1 : from;
  for (let k = 0; k < items.length; k++) {
    const item = items[(start + k) % items.length];
    if (item.dataset.find.startsWith(text) || item.dataset.no?.startsWith(text)) return item;
  }
  return null;
}

// ---------- the safe triangle: is `p` inside the triangle `a b c` (edges included)?
function inside(p, a, b, c) {
  const side = (p1, p2, p3) => (p1[0] - p3[0]) * (p2[1] - p3[1]) - (p2[0] - p3[0]) * (p1[1] - p3[1]);
  const d1 = side(p, a, b), d2 = side(p, b, c), d3 = side(p, c, a);
  return !((d1 < 0 || d2 < 0 || d3 < 0) && (d1 > 0 || d2 > 0 || d3 > 0));
}

// ---------- desktop: three columns hanging from the top band under INDEX.
function cascade(button, panel, signal) {
  panel.className = "menu menu-cascade";
  for (const name of ["role", "aria-modal", "aria-labelledby"]) panel.removeAttribute(name);
  const cols = [0, 1, 2].map((level) => {
    const col = el("ul", "menu-col");
    col.id = `menu-${level}`;
    col.dataset.level = level;
    col.setAttribute("role", "menu");
    col.setAttribute("data-scroll-self", "");
    col.hidden = level > 0;
    return col;
  });
  cols[0].setAttribute("aria-labelledby", button.id);
  panel.replaceChildren(...cols);
  const path = [-1, -1];
  let open = false, pinned = false, dir = "right", hot = null, last = null, built = false;
  let pending = 0, rest = 0, leave = 0, opening = 0;
  const on = (target, type, fn, options) => target.addEventListener(type, fn, { signal, ...options });
  const items = (level) => [...cols[level].querySelectorAll(".menu-row")];
  const rowAt = (target) => target?.closest?.(".menu-row") ?? null;
  const focusInside = () => panel.contains(document.activeElement);

  function fill(level) {
    const keys = path.slice(0, level);
    cols[level].replaceChildren(...rows(keys).map((row, index) => {
      const li = el("li");
      li.setAttribute("role", "none");
      const item = el(row.number ? "a" : "button", "menu-row");
      item.id = `menu-${level}-${index}`;
      item.dataset.level = level;
      item.dataset.index = index;
      item.tabIndex = -1;
      item.setAttribute("role", "menuitem");
      if (!row.number) {
        item.type = "button";
        item.setAttribute("aria-haspopup", "menu");
        item.setAttribute("aria-expanded", "false");
        item.setAttribute("aria-controls", `menu-${level + 1}`);
      }
      li.append(fillRow(item, row));
      return li;
    }));
    cols[level].scrollTop = 0;
    if (level) cols[level].setAttribute("aria-labelledby", `menu-${level - 1}-${path[level - 1]}`);
  }

  // Closes every column deeper than `level` and unlights their path.
  function collapse(level) {
    for (let k = level; k < 2; k++) {
      if (path[k] >= 0) cols[k].querySelector(`#menu-${k}-${path[k]}`)?.setAttribute("aria-expanded", "false");
      path[k] = -1;
      cols[k + 1].hidden = true;
    }
    if (hot && +hot.dataset.level > level) light(null);
  }
  function expand(level, index) {
    clearTimeout(pending);
    if (path[level] === index) return;
    const fresh = cols[level + 1].hidden;
    collapse(level);
    path[level] = index;
    cols[level].querySelector(`#menu-${level}-${index}`).setAttribute("aria-expanded", "true");
    fill(level + 1);
    cols[level + 1].hidden = false;
    if (fresh) wipe(cols[level + 1], dir, 4, T2);
  }
  function light(item) {
    if (hot === item) return;
    if (hot) {
      hot.classList.remove("on");
      hot.tabIndex = -1;
    }
    hot = item;
    if (item) {
      item.classList.add("on");
      item.tabIndex = 0;
    }
  }
  function go(item) {
    if (!item) return;
    const level = +item.dataset.level;
    if (level < 2 && path[level] !== +item.dataset.index) collapse(level);
    light(item);
    item.focus();
  }

  // The pointer is over `item` in column `level`: invert it now, open its column after the open delay.
  function hover(item, now) {
    clearTimeout(pending);
    if (!item) return;
    light(item);
    if (focusInside()) item.focus({ preventScroll: true });
    const level = +item.dataset.level, index = +item.dataset.index;
    if (level === 2 || path[level] === index) return;
    if (now) expand(level, index);
    else pending = setTimeout(() => expand(level, index), OPEN_DELAY);
  }
  // Moving from `a` to `p` heads into the open column after `level`: p lies in the triangle a, near-edge top, near-edge bottom.
  function aiming(level, a, p) {
    const next = cols[level + 1];
    if (!a || next.hidden) return false;
    const r = next.getBoundingClientRect(), x = dir === "right" ? r.left : r.right;
    return inside(p, a, [x, r.top], [x, r.bottom]);
  }

  function place() {
    const css = getComputedStyle(panel), size = (name) => parseFloat(css.getPropertyValue(name));
    const view = document.documentElement.clientWidth, side = size("--band-s");
    const base = [size("--w1"), size("--w2"), size("--w3")], sum = base[0] + base[1] + base[2];
    const frame = Math.max(0, Math.floor(view - 2 * side + 2));
    const fit = sum - 2 > frame;
    let widths = base;
    if (fit) {
      const budget = frame + 2, scale = budget / sum;
      const w0 = Math.floor(base[0] * scale), w1 = Math.floor(base[1] * scale), w2 = Math.min(base[2], budget - w0 - w1);
      widths = [w0, w1 + (budget - w0 - w1 - w2), w2];
    }
    cols.forEach((col, i) => { col.style.width = fit ? `${widths[i]}px` : ""; });
    const w1 = widths[0], total = widths[0] + widths[1] + widths[2] - 2;
    const left = Math.round(button.getBoundingClientRect().left);
    dir = left + total <= view - side + 1 ? "right" : "left";
    panel.dataset.dir = dir;
    if (dir === "right") {
      panel.style.left = `${left}px`;
      panel.style.right = "auto";
    } else {
      const edge = Math.min(view - side + 1, Math.max(left + w1, side - 1 + total));
      panel.style.right = `${view - edge}px`;
      panel.style.left = "auto";
    }
  }

  function show(how) {
    clearTimeout(leave);
    clearTimeout(opening);
    unwipe(panel);
    panel.classList.remove("closing");
    if (how !== "hover") pinned = true;
    if (open) return;
    if (!built) {
      fill(0);
      built = true;
    }
    open = true;
    place();
    panel.hidden = false;
    wipe(cols[0], "drop", 6, T3);
    button.setAttribute("aria-expanded", "true");
  }
  function close(focusButton) {
    clearTimeout(pending);
    clearTimeout(rest);
    clearTimeout(leave);
    clearTimeout(opening);
    if (!open) return;
    open = pinned = false;
    button.setAttribute("aria-expanded", "false");
    if (focusButton) button.focus({ preventScroll: true });
    panel.classList.add("closing");
    wipe(panel, "lift", 4, T2, () => {
      panel.hidden = true;
      panel.classList.remove("closing");
      panel.style.clipPath = "";
      collapse(0);
      light(null);
    });
  }
  function closeLater() {
    clearTimeout(leave);
    if (open && !pinned) leave = setTimeout(() => close(false), CLOSE_DELAY);
  }

  on(panel, "pointermove", (e) => {
    if (e.pointerType === "touch") return;
    clearTimeout(leave);
    const p = [e.clientX, e.clientY], from = last;
    last = p;
    const item = rowAt(e.target), col = e.target.closest?.(".menu-col");
    if (!col) return;
    const level = +col.dataset.level;
    if (level < 2 && path[level] >= 0 && item && +item.dataset.index !== path[level] && aiming(level, from, p)) {
      clearTimeout(pending);
      clearTimeout(rest);
      rest = setTimeout(() => hover(rowAt(document.elementFromPoint(...last)), true), CLOSE_DELAY);
      return;
    }
    clearTimeout(rest);
    if (item !== hot) hover(item, false);
  });
  on(panel, "pointerenter", () => clearTimeout(leave));
  on(panel, "pointerleave", (e) => {
    if (e.pointerType === "touch") return;
    clearTimeout(pending);
    clearTimeout(rest);
    last = null;
    if (!focusInside()) light(null);
    closeLater();
  });
  on(panel, "click", (e) => {
    const item = rowAt(e.target);
    if (!item) return;
    if (item.dataset.level === "2") return close(false);
    expand(+item.dataset.level, +item.dataset.index);
    if (e.detail === 0) go(items(+item.dataset.level + 1)[0]);
  });
  on(panel, "focusin", (e) => { if (rowAt(e.target)) light(rowAt(e.target)); });
  on(panel, "keydown", (e) => {
    const item = rowAt(e.target);
    if (!item || e.altKey || e.ctrlKey || e.metaKey) return;
    const level = +item.dataset.level, list = items(level), i = list.indexOf(item), n = list.length;
    const parent = level ? cols[level - 1].querySelector(`#menu-${level - 1}-${path[level - 1]}`) : null;
    switch (e.key) {
      case "ArrowDown": go(list[(i + 1) % n]); break;
      case "ArrowUp": go(list[(i - 1 + n) % n]); break;
      case "Home": go(list[0]); break;
      case "End": go(list[n - 1]); break;
      case "ArrowRight":
      case "Enter":
      case " ":
        if (level === 2) {
          if (e.key === "Enter") return;
          if (e.key === " ") item.click();
          break;
        }
        expand(level, i);
        go(items(level + 1)[0]);
        break;
      case "ArrowLeft":
      case "Escape":
        if (parent) {
          collapse(level - 1);
          go(parent);
        } else if (e.key === "Escape") close(true);
        break;
      case "Tab":
        close(true);
        return;
      default:
        if (e.key.length !== 1 || e.key === " ") return;
        go(seek(list, i, e.key));
    }
    e.preventDefault();
    e.stopPropagation();
  });
  on(document, "pointerdown", (e) => {
    if (open && !panel.contains(e.target) && !button.contains(e.target)) close(false);
  }, { capture: true });
  on(document, "keydown", (e) => {
    if (open && e.key === "Escape" && !focusInside()) close(document.activeElement === button);
  });
  on(window, "resize", () => { if (open) place(); });

  return {
    get open() { return open; },
    show,
    close,
    toggle(how) {
      if (!open) {
        show(how);
        if (how === "key") go(items(0)[0]);
      } else if (!pinned) pinned = true;
      else close(how === "key");
    },
    key(e) {
      show("key");
      go(e.key === "ArrowUp" ? items(0).at(-1) : items(0)[0]);
    },
    enter() {
      clearTimeout(leave);
      if (!open) opening = setTimeout(() => show("hover"), OPEN_DELAY);
    },
    leave() {
      clearTimeout(opening);
      closeLater();
    },
  };
}

// ---------- phones: a full sheet inside the frame that drills domains, subcategories, components.
function sheet(button, panel, signal) {
  panel.className = "menu menu-sheet";
  panel.removeAttribute("data-dir");
  panel.style.left = panel.style.right = "";
  panel.setAttribute("role", "dialog");
  panel.setAttribute("aria-modal", "true");
  panel.setAttribute("aria-labelledby", "menu-title");
  const tap = (tag, key) => {
    const node = el(tag, "menu-tap", copy(key));
    if (tag === "button") node.type = "button";
    return node;
  };
  const back = tap("button", "menu.back"), shut = tap("button", "menu.close");
  const head = el("div", "menu-head");
  head.append(back, shut);
  const title = el("h2", "menu-title");
  title.id = "menu-title";
  const name = el("span", "menu-name"), total = el("span", "menu-total");
  title.append(name, total);
  let list = el("ul", "menu-list");
  const themesLink = tap("a", "nav.themes"), gallery = tap("a", "nav.gallery");
  themesLink.href = "#themes";
  gallery.href = "gallery/";
  const modes = ["light", "dark"].map((scheme) => {
    const node = tap("button", "mode." + scheme);
    node.classList.add("menu-mode");
    node.dataset.scheme = scheme;
    node.addEventListener("click", () => theme.set(undefined, scheme), { signal });
    return node;
  });
  const foot = el("div", "menu-foot"), modeGroup = el("span", "menu-modes");
  modeGroup.append(...modes);
  foot.append(themesLink, gallery, modeGroup);
  panel.replaceChildren(head, title, list, foot);
  const press = () => modes.forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.scheme === theme.scheme)));
  signal.addEventListener("abort", theme.on(press));
  press();
  let open = false, stack = [];
  const on = (target, type, fn, options) => target.addEventListener(type, fn, { signal, ...options });
  const outside = () => [document.querySelector("main"), document.querySelector(".hud-bottom"), document.querySelector(".ruler")].filter(Boolean);

  function render(focus, animate = true) {
    const domain = catalog.domains[stack[0]];
    back.hidden = !stack.length;
    name.textContent = !stack.length ? copy("nav.index") : stack.length === 1 ? copy("domain." + domain.key) : copy(`group.${domain.key}.${stack[1] + 1}`);
    total.textContent = String(!stack.length ? catalog.names.length : stack.length === 1 ? domain.count : domain.groups[stack[1]][1]);
    const next = el("ul", "menu-list");
    next.setAttribute("data-scroll-self", "");
    next.append(...rows(stack).map((row, index) => {
      const li = el("li"), item = el(row.number ? "a" : "button", "menu-tap menu-item");
      if (!row.number) {
        item.type = "button";
        item.dataset.index = index;
      }
      li.append(fillRow(item, row));
      return li;
    }));
    list.replaceWith(next);
    list = next;
    if (animate) wipe(list, "right", 4, T2);
    (list.querySelectorAll(".menu-item")[focus] ?? list.querySelector(".menu-item")).focus({ preventScroll: true });
  }
  function show() {
    unwipe(panel);
    panel.classList.remove("closing");
    if (open) return;
    open = true;
    stack = [];
    panel.hidden = false;
    wipe(panel, "drop", 6, T3);
    button.setAttribute("aria-expanded", "true");
    lockScroll(true);
    for (const node of outside()) node.inert = true;
    render(0, false);
  }
  function close(focusButton) {
    if (!open) return;
    open = false;
    button.setAttribute("aria-expanded", "false");
    lockScroll(false);
    for (const node of outside()) node.inert = false;
    if (focusButton) button.focus({ preventScroll: true });
    panel.classList.add("closing");
    wipe(panel, "lift", 4, T2, () => {
      panel.hidden = true;
      panel.classList.remove("closing");
      panel.style.clipPath = "";
    });
  }

  on(back, "click", () => {
    const from = stack.pop();
    render(from);
  });
  on(shut, "click", () => close(true));
  on(themesLink, "click", () => close(false));
  on(gallery, "click", () => close(false));
  on(panel, "click", (e) => {
    const item = e.target.closest?.(".menu-item");
    if (!item) return;
    if (item.tagName === "A") return close(false);
    stack.push(+item.dataset.index);
    render(0);
  });
  on(panel, "keydown", (e) => {
    if (e.key === "Escape") {
      e.preventDefault();
      if (stack.length) back.click();
      else close(true);
    } else if (e.key === "Tab") {
      const stops = [...panel.querySelectorAll("button, a")].filter((node) => !node.hidden && node.getClientRects().length);
      const i = stops.indexOf(document.activeElement), n = stops.length;
      e.preventDefault();
      stops[((e.shiftKey ? i - 1 : i + 1) + n) % n].focus();
    }
  });
  on(document, "keydown", (e) => { if (open && e.key === "Escape" && !panel.contains(document.activeElement)) close(true); });
  on(document, "pointerdown", (e) => {
    if (open && !panel.contains(e.target) && !button.contains(e.target)) close(false);
  }, { capture: true });

  return {
    get open() { return open; },
    show,
    close,
    toggle(how) {
      if (open) close(how === "key");
      else show();
    },
    enter() {},
    leave() {},
  };
}

/** Mounts the INDEX menu on `button` and its `panel`; from here on the module owns the button's clicks. */
export function mount(button, panel) {
  let mode = null, ui = null, abort = null;
  const ready = data("catalog").then((c) => { catalog = c; });
  function pick() {
    const want = phone() ? "sheet" : "cascade";
    if (want !== mode) {
      ui?.close(false);
      abort?.abort();
      abort = new AbortController();
      mode = want;
      ui = (want === "sheet" ? sheet : cascade)(button, panel, abort.signal);
      button.setAttribute("aria-haspopup", want === "sheet" ? "dialog" : "menu");
    }
    return ui;
  }
  const when = (fn) => (e) => {
    if (catalog) fn(e);
    else ready.then(() => fn(e));
  };
  button.parentElement.addEventListener("click", (e) => {
    if (!button.contains(e.target)) return;
    e.stopPropagation();
    when(() => pick().toggle(e.detail === 0 ? "key" : "click"))();
  }, true);
  button.addEventListener("keydown", (e) => {
    if (phone() || !["ArrowDown", "ArrowUp", "Enter", " "].includes(e.key)) return;
    e.preventDefault();
    when(() => pick().key(e))();
  });
  button.addEventListener("pointerenter", (e) => { if (e.pointerType === "mouse") when(() => pick().enter())(); });
  button.addEventListener("pointerleave", (e) => { if (e.pointerType === "mouse" && catalog) pick().leave(); });
  const reset = () => {
    if (ui?.open) ui.close(false);
    if (catalog) pick();
  };
  ready.then(pick);
  narrow.addEventListener("change", reset);
  fine.addEventListener("change", reset);
  return {
    open: when(() => pick().show("click")),
    close: () => ui?.close(false),
  };
}
