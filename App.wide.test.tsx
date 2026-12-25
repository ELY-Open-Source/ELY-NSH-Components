import { expect, open, test } from "nsh/test";

// Desktops only: `open` takes no `width` on iOS and Android.
// From WIDE the sidebar is a tree of domains, subcategories and pages.
const WIDE = { width: 1280, height: 800 };

test("the tree opens a domain, then a subcategory, then a page", async () => {
  const app = await open("./App.tsx", WIDE);
  expect(app.shows("0301 KNOB")).toBe(false);
  expect(app.shows("PHYSICAL CONTROLS")).toBe(false);
  await app.press("HARDWARE");
  expect(app.shows("PHYSICAL CONTROLS")).toBe(true);
  await app.press("id:hardware/1");
  await app.press("0301 KNOB");
  await app.waitFor("0301 KNOB >> nth=1");
  await app.waitFor("GAIN");
  expect(app.shows("HARDWARE / PHYSICAL CONTROLS")).toBe(true);
});

test("the page's domain and subcategory open at launch", async () => {
  const app = await open("./App.tsx", { ...WIDE, storage: { page: "0395" } });
  await app.waitFor("0395 TRADINGHOTKEYBAR >> nth=1");
  expect(app.shows("0394 FEEESTIMATOR")).toBe(true);
  expect(app.shows("0399 PORTFOLIOSUMMARY")).toBe(false);
  expect(app.shows("ORDER ENTRY")).toBe(true);
  expect(app.shows("PORTFOLIO")).toBe(true);
  await app.press("id:finance/2");
  expect(app.shows("0394 FEEESTIMATOR")).toBe(false);
});
