import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("UrlField", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "UrlField" } } });
    await app.waitFor("label:Link");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./inputs.tsx", opts("UrlField"));
    await app.keyboard.press("tab");
    await app.type("label:Site", "https://example.com");
    await app.waitFor("text:site=https://example.com");
  });
});
