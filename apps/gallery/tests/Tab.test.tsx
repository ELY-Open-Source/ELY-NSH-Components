import { describe, open, test } from "nsh/test";

const opts = (only: string, platform: "macos" | "ios" = "macos") => ({ platform, width: platform === "ios" ? 375 : 900, height: platform === "ios" ? 815 : 800, host: { params: { only } } });

describe("Tab", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Tab" } } });
    await app.waitFor("role:tab[Mix]");
  });

  test("a press selects it", async () => {
    const app = await open("./nav.tsx", opts("Tab"));
    await app.press("role:tab[Probe C]");
    await app.waitFor("text:tab=C");
  });

  test("the list's arrow keys move to the next tab", async () => {
    const app = await open("./nav.tsx", opts("Tab"));
    await app.keyboard.press("tab");
    await app.keyboard.press("right");
    await app.waitFor("text:tab=B");
  });

  test("a short tab is a 44 pt target on a phone", async () => {
    const app = await open("./nav.tsx", opts("TabNarrow", "ios"));
    await app.waitFor("text:got=tab 44x44");
  });
});
