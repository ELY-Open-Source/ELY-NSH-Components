import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("FieldSet", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "FieldSet" } } });
    await app.waitFor("role:group[Bounce format]");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./forms.tsx", opts("FieldSet"));
    await app.waitFor("role:group[Probe set]");
    expect(app.shows("role:header[Probe set]")).toBe(false);
    await app.keyboard.press("tab");
    await app.type("label:Probe A", "x");
  });
});
