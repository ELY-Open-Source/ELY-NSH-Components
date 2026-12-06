import { describe, open, test } from "nsh/test";

const opts = (only: string, platform: "macos" | "ios" = "macos") => ({ platform, width: 900, height: 800, host: { params: { only } } });

describe("BackButton", () => {
  test("its demo mounts, named Back without a label", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "BackButton" } } });
    await app.waitFor("role:button[Back]");
    await app.waitFor("role:button[Sessions]");
  });

  test("a press reports it", async () => {
    const app = await open("./nav.tsx", opts("BackButton"));
    await app.press("role:button[Back]");
    await app.waitFor("text:got=back");
  });

  test("the keyboard presses it", async () => {
    const app = await open("./nav.tsx", opts("BackButton"));
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:got=back");
  });
});
