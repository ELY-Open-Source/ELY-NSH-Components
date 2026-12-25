import { type ColorScheme, open, test } from "nsh/test";
import manifest from "../manifest.json";
import openedMap from "./opened.json";
import themes from "../themes/index.json";

// tools/snapshots.py collects this directory after each run.
const OUT = ".nsh/snapshots/run";
const SCHEMES: ColorScheme[] = ["light", "dark"];
// A page's first render on a software renderer can take several seconds.
const RENDER = 30_000;
// The window of the Linux snapshots: the wide layout, with the domain tree.
const WIDE = { width: 1896, height: 1031 };
// The gallery's pages: every component with a demo, aliases included.
const pages = manifest.filter((record) => record.demo !== null);
// Pages whose component shows only once opened: the button that opens it and the one that closes it.
const OPENED: Record<string, string[]> = openedMap;

/** Opens the gallery on `page` in the default theme (its stored choice: the iOS agent cannot press a page button
 * scrolled out of view), opens what shows only once opened, and waits for the first render. */
async function openPage(page: (typeof pages)[number], size?: typeof WIDE) {
  const app = await open("../App.tsx", { ...size, storage: { page: page.number, theme: themes[0].id } });
  await app.waitFor(`${page.number} ${page.name}`.toUpperCase() + " >> nth=1", { timeout: RENDER });
  const opened = OPENED[page.number];
  if (opened) {
    await app.press(opened[0]);
    await app.waitFor(opened[1]);
  }
  return app;
}

// One test per page, so each app closes before the next opens.
for (const [name, size] of [["default", undefined], ["wide", WIDE]] as const) {
  for (const page of pages) {
    test(`snapshots ${name} ${page.number}`, async () => {
      const app = await openPage(page, size);
      await app.setColorScheme("light");
      await app.wait(300);
      await app.screenshot(`${OUT}/${themes[0].id}-light/${page.number}.png`);
    }, 120_000);
  }
}
// Themes switch in place on native targets (PRD §10); web modal pages reload per theme in tools/shoot_web.mjs.
for (const page of pages) {
  test(`snapshots themes ${page.number}`, async () => {
    const app = await openPage(page);
    for (const scheme of SCHEMES) {
      await app.setColorScheme(scheme);
      for (const theme of themes) {
        await app.press(`id:themes >> role:button[${theme.name}]`);
        await app.wait(150);
        await app.screenshot(`${OUT}/${theme.id}-${scheme}/${page.number}.png`);
      }
    }
  }, 300_000);
}
