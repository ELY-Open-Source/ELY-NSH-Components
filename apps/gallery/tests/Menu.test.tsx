import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } }, clock: {} });

describe("Menu", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Menu" } }, clock: {} });
    await app.waitFor("label:/./");
  });

  test("a press opens it and an item chooses", async () => {
    const app = await open("./navs.tsx", opts("Menu"));
    await app.press("role:button[Probe menu]");
    await app.press("role:menuitem[Probe new]");
    await app.waitFor("text:got=select new");
  });

  test("resting on a submenu item opens it; its entry chooses", async () => {
    const app = await open("./navs.tsx", opts("Menu"));
    await app.press("role:button[Probe menu]");
    await app.hover("role:menuitem[Probe export]");
    await app.waitFor("role:menuitem[Probe wav]");
    await app.press("role:menuitem[Probe mp3]");
    await app.waitFor("text:got=select mp3");
  });

  test("Return chooses the row focused on opening", async () => {
    const app = await open("./navs.tsx", opts("Menu"));
    await app.press("role:button[Probe menu]");
    await app.waitFor("role:menuitem[Probe new]");
    await app.keyboard.press("up");
    await app.keyboard.press("enter");
    await app.waitFor("text:got=select close");
  });

  test("Right opens a submenu from the keyboard and Left closes it", async () => {
    const app = await open("./navs.tsx", opts("Menu"));
    await app.press("role:button[Probe menu]");
    await app.waitFor("role:menuitem[Probe new]");
    await app.keyboard.press("down");
    await app.keyboard.press("right");
    await app.waitFor("role:menuitem[Probe wav]");
    await app.keyboard.press("left");
    await app.waitUntil(() => !app.texts().includes("Probe wav"));
  });

  test("the arrows and the first focus skip disabled rows", async () => {
    let app = await open("./navs.tsx", opts("MenuSkips"));
    await app.press("role:button[Probe menu]");
    await app.waitFor("role:menuitem[Probe ready]");
    await app.keyboard.press("down");
    await app.keyboard.press("enter");
    await app.waitFor("text:got=select ready");
    app = await open("./navs.tsx", opts("MenuLeading"));
    await app.press("role:button[Probe menu]");
    await app.waitFor("role:menuitem[Probe ready]");
    await app.keyboard.press("enter");
    await app.waitFor("text:got=select ready");
  });

  test("the safe triangle keeps a submenu open while the pointer crosses a sibling toward it", async () => {
    const app = await open("./navs.tsx", opts("MenuAim"));
    await app.press("role:button[Probe menu]");
    await app.hover("role:menuitem[Probe branch]");
    await app.waitFor("role:menuitem[Probe bchild]");
    await app.hover("text:Probe other");
    await app.hover("text:⌘O");
    await app.wait(100);
    await app.waitFor("role:menuitem[Probe bchild]");
    if (app.texts().includes("Probe ochild")) throw new Error("the sibling's submenu took over inside the triangle");
  });

  test("the safe triangle follows a submenu that moved while open", async () => {
    const app = await open("./navs.tsx", opts("MenuMove"));
    await app.press("role:button[Probe menu]");
    await app.hover("role:menuitem[Probe branch]");
    await app.waitFor("role:menuitem[Probe bchild]");
    await app.wait(1500);
    await app.hover("role:menuitem[Probe branch]");
    await app.hover("text:Probe other");
    await app.hover("text:⌘O");
    await app.wait(100);
    await app.waitFor("role:menuitem[Probe bchild]");
    if (app.texts().includes("Probe ochild")) throw new Error("the sibling took over after the menu moved");
  });

  test("leaving an entered submenu closes it after the close delay; a deeper submenu keeps its parents open", async () => {
    const app = await open("./navs.tsx", opts("MenuDeep"));
    await app.press("role:button[Probe menu]");
    await app.hover("role:menuitem[Probe deep]");
    await app.waitFor("role:menuitem[Probe dmid]");
    await app.hover("role:menuitem[Probe dmid]");
    await app.waitFor("role:menuitem[Probe dleaf]");
    await app.hover("role:menuitem[Probe dleaf]");
    await app.wait(450);
    await app.waitFor("role:menuitem[Probe dleaf]");
    await app.waitFor("role:menuitem[Probe dmid]");
    await app.hover("role:button[Probe away]");
    await app.waitUntil(() => !app.texts().includes("Probe dmid"));
  });

  test("Right moves the focus into a submenu the pointer already opened", async () => {
    const app = await open("./navs.tsx", opts("Menu"));
    await app.press("role:button[Probe menu]");
    await app.waitFor("role:menuitem[Probe new]");
    await app.keyboard.press("down");
    await app.hover("role:menuitem[Probe export]");
    await app.waitFor("role:menuitem[Probe wav]");
    await app.keyboard.press("right");
    await app.keyboard.press("enter");
    await app.waitFor("text:got=select wav");
  });
});
