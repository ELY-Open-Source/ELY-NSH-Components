import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("SignupForm", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "SignupForm" } } });
    await app.waitFor("role:button[Create account]");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./forms.tsx", opts("SignupForm"));
    await app.type("label:Name", "Ada");
    await app.type("label:Email", "ada@example.com");
    await app.type("label:Password", "secret");
    await app.type("label:Confirm password", "secrets");
    await app.press("role:button[Create account]");
    await app.waitFor("role:alert[Passwords do not match]");
    expect(app.shows("text:signup=")).toBe(true);
    await app.clear("label:Confirm password");
    await app.type("label:Confirm password", "secret");
    await app.press("role:button[Create account]");
    await app.waitFor("text:signup=Ada,ada@example.com,secret,secret");
  });
});
