import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("FormField", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "FormField" } } });
    await app.waitFor("role:group[Track name, Required]");
    await app.type("label:Track name", "Night");
    await app.waitFor("text:Night");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./forms.tsx", opts("FormField"));
    await app.waitFor("role:group[Probe field, Required]");
    await app.waitFor("role:alert[Probe error]");
    await app.keyboard.press("tab");
    await app.type("label:Probe input", "x");
  });
});
