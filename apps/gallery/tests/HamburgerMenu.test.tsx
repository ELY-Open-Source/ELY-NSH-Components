import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("HamburgerMenu", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "HamburgerMenu" } } });
    await app.waitFor("label:/./");
  });

  test("the three-line button opens it", async () => {
    const app = await open("./navs.tsx", opts("HamburgerMenu"));
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.press("role:menuitem[Probe new]");
    await app.waitFor("text:got=select new");
  });
});
