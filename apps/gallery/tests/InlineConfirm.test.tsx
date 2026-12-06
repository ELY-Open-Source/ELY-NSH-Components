import { describe, open, test } from "nsh/test";

const opts = (only: string, platform: "macos" | "ios" = "macos") => ({ platform, width: 900, height: 900, host: { params: { only } } });

describe("InlineConfirm", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "InlineConfirm" } } });
    await app.waitFor("role:button[Delete take]");
  });

  test("it asks in place; Yes confirms", async () => {
    const app = await open("./overlays.tsx", opts("InlineConfirm"));
    await app.press("role:button[Probe delete]");
    await app.waitFor("text:Are you sure?");
    await app.press("role:button[Yes]");
    await app.waitFor("text:got=confirm");
    await app.waitFor("role:button[Probe delete]");
  });

  test("No and Escape put the button back", async () => {
    const app = await open("./overlays.tsx", opts("InlineConfirm"));
    await app.press("role:button[Probe delete]");
    await app.press("role:button[No]");
    await app.waitFor("role:button[Probe delete]");
    await app.press("role:button[Probe delete]");
    await app.waitFor("text:Are you sure?");
    await app.keyboard.press("escape");
    await app.waitFor("role:button[Probe delete]");
    if (app.shows("text:got=confirm")) throw new Error("declining confirmed");
  });
});
