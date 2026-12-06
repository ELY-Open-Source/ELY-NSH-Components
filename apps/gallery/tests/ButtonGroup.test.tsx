import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });

describe("ButtonGroup", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "ButtonGroup" } } });
    await app.waitFor("label:Range");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./buttons.tsx", opts("ButtonGroup"));
    expect(app.shows("label:Range")).toBe(true);
    await app.keyboard.press("tab");
    await app.keyboard.press("space");
    await app.waitFor("text:range=Day");
    await app.keyboard.press("right");
    await app.keyboard.press("right");
    await app.keyboard.press("space");
    await app.waitFor("text:range=Month");
  });
});
