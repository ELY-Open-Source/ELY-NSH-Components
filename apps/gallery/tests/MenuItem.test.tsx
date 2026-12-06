import { describe, open, test } from "nsh/test";

const opts = (only: string, platform: "macos" | "ios" = "macos") => ({ platform, width: 900, height: 800, host: { params: { only } } });

describe("MenuItem", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "MenuItem" } } });
    await app.waitFor("role:menuitem[Duplicate]");
  });

  test("choosing an action reports it; a setting is a checkable item", async () => {
    const app = await open("./nav.tsx", opts("MenuItem"));
    await app.press("role:menuitem[Probe act]");
    await app.waitFor("text:got=act");
    await app.press("role:menuitemcheckbox[Probe flag]");
    await app.waitFor("text:checked=true");
  });

  test("the keyboard chooses it", async () => {
    const app = await open("./nav.tsx", opts("MenuItem"));
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:got=act");
  });

  test("the demo binds the shortcuts it shows", async () => {
    const app = await open("./stage.tsx", { platform: "macos", host: { params: { demo: "MenuItem" } } });
    await app.waitFor("text:01");
    await app.keyboard.press("cmd+d");
    await app.waitFor("text:02");
  });

  test("a short item is a 44 pt target on a phone", async () => {
    const app = await open("./nav.tsx", { platform: "ios", width: 375, height: 815, host: { params: { only: "MenuNarrow" } } });
    await app.waitFor("text:got=menu 44x44");
  });
});
