import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 800, host: { params: { only } } });

describe("Box", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Box" } } });
    await app.waitFor("text:Route each channel to its own stem.");
  });

  test("pads its content by one gap on every side", async () => {
    const app = await open("./layout.tsx", opts("Box"));
    await app.waitFor("text:at=24,24,39x17");
  });
});
