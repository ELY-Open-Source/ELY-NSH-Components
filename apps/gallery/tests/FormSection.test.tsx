import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("FormSection", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "FormSection" } } });
    await app.waitFor("role:header[Routing]");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./forms.tsx", opts("FormSection"));
    await app.waitFor("role:group[Probe section]");
    await app.waitFor("role:header[Probe section]");
    await app.keyboard.press("tab");
    await app.type("label:Probe B", "x");
  });
});
