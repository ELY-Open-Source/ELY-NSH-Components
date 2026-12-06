import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("FormWizard", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "FormWizard" } } });
    await app.waitFor("role:header[Setup]");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./forms.tsx", opts("FormWizard"));
    await app.waitFor("role:header[One]");
    expect(app.shows("role:button[Back]")).toBe(false);
    await app.press("role:button[Next]");
    await app.waitFor("text:step=2");
    await app.waitFor("role:header[Two]");
    await app.press("role:button[Back]");
    await app.waitFor("text:step=1");
    await app.press("role:button[Next]");
    await app.press("role:button[Next]");
    await app.waitFor("text:step=3");
    await app.press("role:button[Finish]");
    await app.waitFor("text:wizard=done");
  });
});
