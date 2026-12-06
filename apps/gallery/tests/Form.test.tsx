import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("Form", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Form" } } });
    await app.waitFor("role:header[Session settings]");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./forms.tsx", opts("Form"));
    await app.waitFor("role:header[Probe form]");
    await app.keyboard.press("tab");
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:form=sent");
  });
});
