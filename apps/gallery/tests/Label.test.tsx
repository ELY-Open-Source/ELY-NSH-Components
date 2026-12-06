import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("Label", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Label" } } });
    await app.waitFor("text:INPUT GAIN");
  });

  test("shows its words uppercased", async () => {
    const app = await open("./display.tsx", opts("Label"));
    await app.waitFor("text:PROBE LABEL");
  });
});
