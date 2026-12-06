import { describe, open, test } from "nsh/test";

const opts = (only: string, platform: "macos" | "ios" = "macos") => ({ platform, width: 900, height: 900, host: { params: { only } }, clock: {} });

describe("Coachmark", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Coachmark" } }, clock: {} });
    await app.waitFor("role:button[Record]");
  });

  test("it is open at first and Done closes it", async () => {
    const app = await open("./overlays.tsx", opts("Coachmark"));
    await app.waitFor("text:Probe tip");
    await app.press("role:button[Done]");
    await app.waitFor("text:got=open false");
  });

  test("a press elsewhere leaves it open; Escape closes it", async () => {
    const app = await open("./overlays.tsx", opts("Coachmark"));
    await app.waitFor("text:Probe tip");
    await app.press("role:button[Probe away]");
    await app.wait(400);
    if (!app.shows("text:Probe tip")) throw new Error("a stray press closed the coachmark");
    await app.keyboard.press("escape");
    await app.waitFor("text:got=open false");
  });
});
