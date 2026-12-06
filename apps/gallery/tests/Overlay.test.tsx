import { describe, open, test } from "nsh/test";

const opts = (only: string, platform: "macos" | "ios" = "macos") => ({ platform, width: 900, height: 900, host: { params: { only } } });

describe("Overlay", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Overlay" } } });
    await app.waitFor("role:button[Render mix]");
  });

  test("it shows its content alone, named by its title", async () => {
    const app = await open("./overlays.tsx", opts("Overlay"));
    await app.press("role:button[Probe open]");
    await app.waitFor("role:group[Probe panel]");
    await app.waitFor("text:Probe content");
  });
});
