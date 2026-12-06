import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("CurrencyInput", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "CurrencyInput" } } });
    await app.waitFor("label:Session fee");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./numbers.tsx", opts("CurrencyInput"));
    expect(app.shows("text:$")).toBe(true);
    await app.keyboard.press("tab");
    await app.keyboard.press("up");
    await app.waitFor("text:price=10.5");
  });
});
