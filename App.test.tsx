import { expect, open, test } from "nsh/test";

test("pages switch and the hotkey bar reports its action", async () => {
  // The component list is virtualized: start on page 0394, which builds the rows around it.
  const app = await open("./App.tsx", { storage: { page: "0394" } });
  await app.press("0395 TRADINGHOTKEYBAR");
  await app.waitFor("BUY [F1]");
  await app.press("SELL [F2]");
  await app.waitFor("LAST: SELL");
});

test("the button page counts presses", async () => {
  const app = await open("./App.tsx");
  await app.press("CREATE NEW");
  await app.waitFor("PRESSED: 1");
});

test("a theme switch keeps the page state", async () => {
  const app = await open("./App.tsx");
  await app.press("CREATE NEW");
  await app.press("COBALT");
  await app.press("ORTHOGRAPHIC");
  expect(app.shows("PRESSED: 1")).toBe(true);
});

test("every theme applies", async () => {
  const app = await open("./App.tsx");
  for (const name of ["ORTHOGRAPHIC", "AMBER", "VOLT", "PHOSPHOR", "VERDIGRIS", "CYANOTYPE", "COBALT", "ULTRAVIOLET", "MAGENTA", "CARMINE"]) {
    await app.press(name);
  }
  expect(app.shows("ELY NSH UI GALLERY")).toBe(true);
});
