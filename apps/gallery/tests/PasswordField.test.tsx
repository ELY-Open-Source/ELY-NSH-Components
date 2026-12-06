import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("PasswordField", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "PasswordField" } } });
    await app.waitFor("label:Password");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./inputs.tsx", opts("PasswordField"));
    await app.keyboard.press("tab");
    await app.type("label:Password", "s3cret");
    await app.waitFor("text:password=s3cret");
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("role:button[Hide password]");
    await app.keyboard.press("space");
    await app.waitFor("role:button[Show password]");
  });
});
