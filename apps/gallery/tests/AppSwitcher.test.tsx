import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("AppSwitcher", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "AppSwitcher" } } });
    await app.waitFor("label:/./");
  });

  test("the arrows move to the next app and Return chooses it", async () => {
    const app = await open("./navs.tsx", opts("AppSwitcher"));
    await app.waitFor("text:SE");
    await app.keyboard.press("tab");
    await app.keyboard.press("right");
    await app.keyboard.press("enter");
    await app.waitFor("text:got=app seq");
  });
});
