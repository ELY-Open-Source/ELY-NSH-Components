import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("Indicator", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Indicator" } } });
    await app.waitFor("role:button[Takes inbox, 3 new items]");
  });

  test("role, label and keyboard: the count rides in its name", async () => {
    const app = await open("./feedback.tsx", opts("Indicator"));
    await app.waitFor("role:button[Probe inbox, 3 new items]");
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:pressed=1");
  });

  test("with no label its name is its icon's action", async () => {
    const app = await open("./feedback.tsx", opts("IndicatorBare"));
    await app.waitFor("role:button[Record, 3 new items]");
  });
});
