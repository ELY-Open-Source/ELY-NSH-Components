import { describe, expect, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } }, clock: {} });

describe("HoldButton", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "HoldButton" } }, clock: {} });
    await app.waitFor("role:button[/^Erase, /]");
  });

  test("role, label and keyboard", async () => {
    const app = await open("./buttons.tsx", opts("HoldButton"));
    // A short Enter lets go at once, so nothing is confirmed.
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.wait(900);
    expect(app.shows("text:hold=0")).toBe(true);
    // A 500 ms long press lets go before 800 ms; a press held past 800 ms confirms (keys cannot be held here, A51).
    await app.longPress("role:button[/^Erase, /]");
    await app.wait(900);
    expect(app.shows("text:hold=0")).toBe(true);
    await app.dragAndHold("role:button[/^Erase, /]", { x: 0, y: 0 });
    await app.wait(900);
    await app.drop();
    await app.waitFor("text:hold=1");
  });

  test("under reduced motion a timer keeps the hold's length", async () => {
    const app = await open("./buttons.tsx", { ...opts("HoldButton"), reducedMotion: true });
    await app.longPress("role:button[/^Erase, /]");
    await app.wait(900);
    expect(app.shows("text:hold=0")).toBe(true);
    await app.dragAndHold("role:button[/^Erase, /]", { x: 0, y: 0 });
    await app.wait(900);
    await app.drop();
    await app.waitFor("text:hold=1");
  });
});
