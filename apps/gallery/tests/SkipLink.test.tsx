import { describe, open, test } from "nsh/test";

const opts = (only: string, platform: "macos" | "ios" = "macos") => ({ platform, width: 900, height: 800, host: { params: { only } } });

describe("SkipLink", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "SkipLink" } } });
    await app.waitFor("role:link[Skip to content]");
  });

  test("the first Tab reaches it and Return opens its target", async () => {
    const app = await open("./nav.tsx", opts("SkipLink"));
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:got=focus main");
  });
});
