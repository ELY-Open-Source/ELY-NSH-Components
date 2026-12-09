import { type App, type ColorScheme, open, test } from "nsh/test";
import manifest from "../manifest.json";
import themes from "../themes/index.json";

// tools/snapshots.py collects this directory after each run.
const OUT = ".nsh/snapshots/run";
const SCHEMES: ColorScheme[] = ["light", "dark"];
// The gallery's pages: every component with a demo, aliases included.
const pages = manifest.filter((record) => record.demo !== null);
// Pages whose component shows only once opened: the button that opens it and the one that closes it.
const OPENED: Record<string, [string, string]> = {
  "0181": ["DELETE RECORD", "CANCEL"],
  "0392": ["CLOSE POSITION", "CANCEL"],
};

/** Shoots every gallery page in the current theme; false on a headless run, which draws nothing. */
async function shootPages(app: App, folder: string): Promise<boolean> {
  for (const page of pages) {
    await app.press(`${page.number} ${page.name}`.toUpperCase());
    await app.waitFor(`${page.number} ${page.name}`.toUpperCase() + " >> nth=1");
    const opened = OPENED[page.number];
    if (opened) {
      await app.press(opened[0]);
      await app.waitFor(opened[1]);
    }
    await app.wait(300);
    const png = await app.screenshot(`${OUT}/${folder}/${page.number}.png`);
    if (opened) await app.press(opened[1]);
    if (png.length === 0) return false;
  }
  return true;
}

test("snapshots: every page in the default theme", async () => {
  const app = await open("../App.tsx");
  await app.setColorScheme("light");
  await shootPages(app, `${themes[0].id}-light`);
}, 1_800_000);

test("snapshots: every page in every theme, light and dark", async () => {
  const app = await open("../App.tsx");
  for (const scheme of SCHEMES) {
    await app.setColorScheme(scheme);
    for (const theme of themes) {
      await app.press(theme.name);
      if (!(await shootPages(app, `${theme.id}-${scheme}`))) return;
    }
  }
}, 7_200_000);
