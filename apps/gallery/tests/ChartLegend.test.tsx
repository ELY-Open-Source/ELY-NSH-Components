import { describe, open, test } from "nsh/test";

describe("ChartLegend", () => {
  test("its demo mounts and a key hides its series from the keyboard", async () => {
    const app = await open("./stage.tsx", { platform: "macos" as const, host: { params: { demo: "ChartLegend" } } });
    await app.waitFor("label:Hide Drums");
    await app.keyboard.press("Tab");
    await app.keyboard.press("Enter");
    await app.waitFor("label:Show Drums");
  });

  test("a press shows a hidden series again", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "ChartLegend" } } });
    await app.press("label:Hide Bass");
    await app.press("label:Show Bass");
    await app.waitFor("label:Hide Bass");
  });
});
