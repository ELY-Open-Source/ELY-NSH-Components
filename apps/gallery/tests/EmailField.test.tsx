import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("EmailField", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "EmailField" } } });
    await app.waitFor("label:Email");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./inputs.tsx", opts("EmailField"));
    await app.keyboard.press("tab");
    await app.type("label:Email", "ada@example.com");
    await app.waitFor("text:email=ada@example.com");
  });
});
