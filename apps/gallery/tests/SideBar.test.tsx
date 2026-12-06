import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("SideBar", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "SideBar" } } });
    await app.waitFor("label:/./");
  });

  test("Tab reaches the first link and Return opens it", async () => {
    const app = await open("./navs.tsx", opts("SideBar"));
    await app.waitFor("text:PROBE STUDIO");
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:got=open #mix");
  });
});
