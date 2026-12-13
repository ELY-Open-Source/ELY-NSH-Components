// The HUD: sheet readout and name, the scroll ruler, cursor probes on the frame, the light and dark switch, the boot.
import { copy, decode, fine, intent, onScroll, pad, quantize, scroll, scrollTo, theme } from "./core.js";

const MINOR = 4;

export function hud() {
  const root = document.documentElement;
  const sections = [...document.querySelectorAll("main > .sheet")];
  const sheet = document.querySelector(".hud-sheet"), name = document.querySelector(".hud-name");
  const ruler = document.querySelector(".ruler"), frame = document.querySelector(".frame");
  const probeX = frame.querySelector(".probe-x"), probeY = frame.querySelector(".probe-y");
  const marker = document.createElement("i");
  marker.className = "marker";
  let tops = [], steps = 1, current = -1, height = 0;

  function layout() {
    tops = sections.map((s) => s.getBoundingClientRect().top + scrollY);
    const doc = document.documentElement.scrollHeight;
    height = ruler.clientHeight;
    steps = sections.length * MINOR;
    ruler.replaceChildren();
    sections.forEach((section, i) => {
      const end = i + 1 < sections.length ? tops[i + 1] : doc;
      for (let k = 0; k < MINOR; k++) {
        const tick = document.createElement("i");
        tick.className = k ? "tick" : "major";
        tick.style.top = `${Math.round((tops[i] + (end - tops[i]) * k / MINOR) / doc * height)}px`;
        ruler.append(tick);
      }
      const jump = document.createElement("button");
      jump.type = "button";
      jump.tabIndex = -1;
      jump.style.top = `${Math.round(tops[i] / doc * height)}px`;
      jump.addEventListener("click", () => scrollTo(section));
      ruler.append(jump);
    });
    ruler.append(marker);
    update();
  }

  function update() {
    const middle = scroll.y + innerHeight / 2;
    let i = 0;
    while (i + 1 < tops.length && tops[i + 1] <= middle) i += 1;
    if (i !== current) {
      current = i;
      decode(sheet, copy("sheet", { n: pad(i + 1), total: pad(sections.length) }), 4);
      decode(name, sections[i].dataset.name, 4);
    }
    marker.style.top = `${Math.round(quantize(scroll.limit ? scroll.y / scroll.limit : 0, steps) * height)}px`;
  }

  const modes = [...document.querySelectorAll(".mode-item")];
  const pressMode = () => modes.forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.scheme === theme.scheme)));
  modes.forEach((b) => b.addEventListener("click", () => theme.set(undefined, b.dataset.scheme)));
  theme.on(pressMode);
  pressMode();
  intent(document.querySelector(".hud-top"), 24);

  addEventListener("pointermove", (e) => {
    if (e.pointerType !== "mouse" || !fine.matches) return;
    const r = frame.getBoundingClientRect();
    const inside = e.clientX > r.left && e.clientX < r.right && e.clientY > r.top && e.clientY < r.bottom;
    frame.classList.toggle("pointing", inside);
    probeX.style.left = `${Math.round((e.clientX - r.left) / 8) * 8}px`;
    probeY.style.top = `${Math.round((e.clientY - r.top) / 8) * 8}px`;
  }, { passive: true });
  root.addEventListener("pointerleave", () => frame.classList.remove("pointing"));

  onScroll(update);
  new ResizeObserver(layout).observe(document.body);
  document.fonts.ready.then(() => {
    frame.classList.add("on");
    for (const item of document.querySelectorAll(".nav-item, .brand span")) decode(item, item.textContent, 4);
  });
}
