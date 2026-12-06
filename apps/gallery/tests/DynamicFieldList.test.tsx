import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("DynamicFieldList", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "DynamicFieldList" } } });
    await app.waitFor("role:button[Remove Mara Linden]");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./forms.tsx", opts("DynamicFieldList"));
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:rows=|1");
    await app.type("label:Probe list", "Mara");
    await app.waitFor("text:rows=Mara|1");
    await app.press("role:button[Remove Mara]");
    await app.waitFor("text:rows=|0");
  });
});
