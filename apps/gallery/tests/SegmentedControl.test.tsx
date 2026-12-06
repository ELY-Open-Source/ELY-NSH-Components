import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("SegmentedControl", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "SegmentedControl" } } });
    await app.waitFor("label:Division");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./selects.tsx", opts("SegmentedControl"));
    await app.keyboard.press("tab");
    await app.keyboard.press("right");
    await app.keyboard.press("space");
    await app.waitFor("text:division=1/8");
    await app.press("role:button[1/16]");
    await app.waitFor("text:division=1/16");
  });
});
