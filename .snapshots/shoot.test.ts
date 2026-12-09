import { type ColorScheme, open, test } from "nsh/test";
import manifest from "../manifest.json";
import themes from "../themes/index.json";

// tools/snapshots.py collects this directory after each run.
const OUT = ".nsh/snapshots/run";
const SCHEMES: ColorScheme[] = ["light", "dark"];
// A page's first render on Omarchy's software renderer can take several seconds.
const RENDER = 30_000;
// The gallery's pages: every component with a demo, aliases included.
const pages = manifest.filter((record) => record.demo !== null);
// Pages whose component shows only once opened: the button that opens it and the one that closes it.
const OPENED: Record<string, [string, string]> = {
  "0181": ["DELETE RECORD", "CANCEL"],
  "0392": ["CLOSE POSITION", "CANCEL"],
};

/** Opens the gallery on each page in `theme` (its stored choice: the iOS agent cannot press a page button scrolled
 * out of view) and shoots it into `folder`. */
async function shootPages(theme: string, scheme: ColorScheme, folder: string): Promise<void> {
  for (const page of pages) {
    const app = await open("../App.tsx", { storage: { page: page.number, theme } });
    await app.setColorScheme(scheme);
    await app.waitFor(`${page.number} ${page.name}`.toUpperCase() + " >> nth=1", { timeout: RENDER });
    const opened = OPENED[page.number];
    if (opened) {
      await app.press(opened[0]);
      await app.waitFor(opened[1]);
    }
    await app.wait(300);
    await app.screenshot(`${OUT}/${folder}/${page.number}.png`);
  }
}

test("snapshots: every page in the default theme", async () => {
  await shootPages(themes[0].id, "light", `${themes[0].id}-light`);
}, 1_800_000);

test("snapshots: every page in every theme, light and dark", async () => {
  for (const scheme of SCHEMES) {
    for (const theme of themes) {
      await shootPages(theme.id, scheme, `${theme.id}-${scheme}`);
    }
  }
}, 7_200_000);
