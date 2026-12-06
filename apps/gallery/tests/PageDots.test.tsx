import { describe, open, test } from "nsh/test";

const opts = (only: string, platform: "macos" | "ios" = "macos") => ({ platform, width: 900, height: 800, host: { params: { only } } });

describe("PageDots", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "PageDots" } } });
    await app.waitFor("role:button[Page 1 of 5]");
  });

  test("a press on a dot reports its page", async () => {
    const app = await open("./nav.tsx", opts("PageDots"));
    await app.press("role:button[Page 5 of 5]");
    await app.waitFor("text:step=5");
  });

  test("the keyboard presses a dot", async () => {
    const app = await open("./nav.tsx", opts("PageDots"));
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:step=1");
  });
});
