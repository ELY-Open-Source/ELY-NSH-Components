import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("PhoneField", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "PhoneField" } } });
    await app.waitFor("label:Phone");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./inputs.tsx", opts("PhoneField"));
    await app.keyboard.press("tab");
    await app.type("label:Phone", "+1 555 0100");
    await app.waitFor("text:phone=+1 555 0100");
  });
});
