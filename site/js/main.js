// Boots the page: the frame and HUD, then every sheet at once so heights settle before anyone jumps to a sheet.
import { reveal, scrollTo } from "./core.js";
import { hud } from "./hud.js";

const modules = {
  hero: () => import("./hero.js"),
  projection: () => import("./projection.js"),
  instruments: () => import("./instruments.js"),
  domains: () => import("./domains.js"),
  themes: () => import("./themes.js"),
  budget: () => import("./budget.js"),
  targets: () => import("./targets.js"),
};

hud();
const mounts = [...document.querySelectorAll("[data-module]")].map((section) =>
  modules[section.dataset.module]().then((m) => m.mount(section)).catch((error) => console.error(section.id, error)));
reveal();
// A link to a sheet lands again once the sheets above it have their final height.
Promise.all(mounts).then(() => {
  const target = location.hash && document.getElementById(decodeURIComponent(location.hash.slice(1)));
  if (target) scrollTo(target, true);
});

const button = document.getElementById("index-button");
let menu;
const loadMenu = () => (menu ??= import("./menu.js").then((m) => m.mount(button, document.getElementById("menu"))));
button.addEventListener("pointerenter", loadMenu, { once: true });
button.addEventListener("focus", loadMenu, { once: true });
button.addEventListener("click", () => loadMenu().then((m) => m.open()), { once: true });
(window.requestIdleCallback ?? setTimeout)(loadMenu);
