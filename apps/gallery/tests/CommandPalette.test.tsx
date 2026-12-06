import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 900, host: { params: { only } } });

describe("CommandPalette", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "CommandPalette" } } });
    await app.waitFor("label:/./");
  });

  test("typing filters and Return chooses", async () => {
    const app = await open("./navs.tsx", opts("CommandPalette"));
    await app.press("role:button[Probe palette]");
    await app.waitFor("text:Probe bounce");
    await app.type("label:Probe commands", "rend");
    await app.keyboard.press("enter");
    await app.waitFor("text:got=select render");
  });

  test("Escape on an empty query closes it", async () => {
    const app = await open("./navs.tsx", opts("CommandPalette"));
    await app.press("role:button[Probe palette]");
    await app.waitFor("text:Probe bounce");
    await app.keyboard.press("escape");
    await app.waitFor("text:got=closed");
  });
});
