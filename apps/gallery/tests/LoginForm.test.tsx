import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("LoginForm", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "LoginForm" } } });
    await app.waitFor("role:button[Log in]");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./forms.tsx", opts("LoginForm"));
    await app.press("role:button[Log in]");
    await app.waitFor("role:alert[Required]");
    await app.type("label:Email", "ada@example");
    await app.type("label:Password", "pw");
    await app.keyboard.press("enter");
    await app.waitFor("role:alert[Enter a valid email address]");
    await app.type("label:Email", ".com");
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:login=ada@example.com,pw");
    await app.press("role:button[Forgot password]");
    await app.waitFor("text:login=forgot");
  });
});
