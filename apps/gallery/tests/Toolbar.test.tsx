import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("Toolbar", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Toolbar" } } });
    await app.waitFor("label:/./");
  });

  test("the arrows move between its buttons", async () => {
    const app = await open("./navs.tsx", opts("Toolbar"));
    await app.keyboard.press("tab");
    await app.keyboard.press("right");
    await app.keyboard.press("enter");
    await app.waitFor("text:got=press copy");
  });
});
