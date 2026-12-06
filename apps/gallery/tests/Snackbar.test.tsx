import { describe, open, test } from "nsh/test";

const opts = (only: string, platform: "macos" | "ios" = "macos") => ({ platform, width: 900, height: 900, host: { params: { only } }, clock: {} });

describe("Snackbar", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Snackbar" } }, clock: {} });
    await app.waitFor("role:button[Remove take]");
  });

  test("its action reports", async () => {
    const app = await open("./overlays.tsx", opts("Snackbar"));
    await app.press("role:button[Probe open]");
    await app.press("role:button[Probe undo]");
    await app.waitFor("text:got=action 1");
  });

  test("its action reports once, even pressed again as it leaves", async () => {
    const app = await open("./overlays.tsx", opts("Snackbar"));
    await app.press("role:button[Probe open]");
    await app.press("role:button[Probe undo]");
    await app.waitFor("text:got=action 1");
    if (app.shows("role:button[Probe undo]")) await app.press("role:button[Probe undo]");
    await app.wait(300);
    if (app.shows("text:got=action 2")) throw new Error("one undo fired twice");
  });
});
