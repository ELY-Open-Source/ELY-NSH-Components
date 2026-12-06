import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("TextArea", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "TextArea" } } });
    await app.waitFor("label:Notes");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./inputs.tsx", opts("TextArea"));
    await app.keyboard.press("tab");
    await app.type("label:Notes", "Mix bus too hot at the drop");
    await app.waitFor("text:notes=Mix bus too hot at t");
    expect(app.shows("text:20/20")).toBe(true);
  });
});
