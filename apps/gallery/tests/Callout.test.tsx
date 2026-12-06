import { describe, open, test } from "nsh/test";

const opts = (only: string, platform: "macos" | "ios" = "macos") => ({ platform, width: 900, height: 900, storage: { only } });

describe("Callout", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { storage: { demo: "Callout" } });
    await app.waitFor("role:button[Limiter]");
  });

  test("a press shows the note", async () => {
    const app = await open("./overlays.tsx", opts("Callout"));
    await app.press("role:button[Probe target]");
    await app.waitFor("text:Probe note");
  });
});
