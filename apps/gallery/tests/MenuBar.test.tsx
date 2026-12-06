import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } }, clock: {} });

describe("MenuBar", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "MenuBar" } }, clock: {} });
    await app.waitFor("label:/./");
  });

  test("each top entry opens its own menu", async () => {
    const app = await open("./navs.tsx", opts("MenuBar"));
    await app.press("role:button[Probe edit]");
    await app.press("role:menuitem[Probe undo]");
    await app.waitFor("text:got=select undo");
  });

  test("submenus link by parent in any order, and a disabled menu does not open", async () => {
    const app = await open("./navs.tsx", opts("MenuBarTangled"));
    await app.press("role:button[Probe top]");
    await app.hover("role:menuitem[Probe middle]");
    await app.waitFor("role:menuitem[Probe leaf]");
    await app.press("role:menuitem[Probe leaf]");
    await app.waitFor("text:got=select leaf");
    const refused = await app.press("role:button[Probe locked]").then(() => false, (e) => String(e).includes("is disabled"));
    if (!refused) throw new Error("a disabled menu took a press");
    if (app.texts().includes("Probe hidden")) throw new Error("a disabled menu opened");
  });

  test("hovering a disabled top while a menu is open opens nothing", async () => {
    const app = await open("./navs.tsx", opts("MenuBarTangled"));
    await app.press("role:button[Probe top]");
    await app.waitFor("role:menuitem[Probe middle]");
    await app.hover("role:button[Probe locked]");
    await app.wait(400);
    if (app.texts().includes("Probe hidden")) throw new Error("a disabled top opened on hover");
  });
});
