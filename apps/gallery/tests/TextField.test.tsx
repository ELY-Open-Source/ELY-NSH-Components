import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("TextField", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "TextField" } } });
    await app.waitFor("label:Track name");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./inputs.tsx", opts("TextField"));
    await app.keyboard.press("tab");
    await app.type("label:Name", "Ada\n");
    await app.waitFor("text:name=Ada");
    await app.waitFor("text:submitted=Ada");
  });
});
