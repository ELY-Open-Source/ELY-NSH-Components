import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("ValidationSummary", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "ValidationSummary" } } });
    await app.waitFor("role:alert[Fields with errors: 2]");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./forms.tsx", opts("ValidationSummary"));
    await app.waitFor("role:alert[Fields with errors: 2]");
    await app.keyboard.press("tab");
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:summary=1");
  });
});
