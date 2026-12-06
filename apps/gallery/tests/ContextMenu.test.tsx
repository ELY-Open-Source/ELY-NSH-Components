import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("ContextMenu", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "ContextMenu" } } });
    await app.waitFor("label:/./");
  });

  test("the secondary click on the area opens it", async () => {
    const app = await open("./navs.tsx", opts("ContextMenu"));
    await app.rightClick("text:Probe area");
    await app.press("role:menuitem[Probe new]");
    await app.waitFor("text:got=select new");
  });

  test("Shift+F10 on the focused area opens the same entries under it", async () => {
    const app = await open("./navs.tsx", opts("ContextMenu"));
    await app.waitFor("label:Probe channel");
    await app.keyboard.press("tab");
    await app.keyboard.press("shift+f10");
    await app.press("role:menuitem[Probe close]");
    await app.waitFor("text:got=select close");
  });
});
