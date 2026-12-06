import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("ToggleChip", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "ToggleChip" } } });
    await app.waitFor("label:Solo");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./toggles.tsx", opts("ToggleChip"));
    expect(app.shows("role:checkbox[Solo]")).toBe(true);
    await app.keyboard.press("tab");
    await app.keyboard.press("space");
    await app.waitFor("text:solo=true");
    await app.press("role:checkbox[Solo]");
    await app.waitFor("text:solo=false");
  });
});
