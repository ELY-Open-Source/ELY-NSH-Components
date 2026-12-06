import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("ConsentForm", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "ConsentForm" } } });
    await app.waitFor("role:checkbox[I accept the terms]");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./forms.tsx", opts("ConsentForm"));
    expect(app.enabled("role:button[Accept]")).toBe(false);
    await app.keyboard.press("tab");
    await app.keyboard.press("space");
    await app.press("role:button[Accept]");
    await app.waitFor("text:consent=accept");
    await app.press("role:button[Decline]");
    await app.waitFor("text:consent=decline");
  });
});
