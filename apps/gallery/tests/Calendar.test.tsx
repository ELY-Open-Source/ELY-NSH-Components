import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } }, clock: {} });
const tabs = async (app: any, n: number) => { for (let i = 0; i < n; i++) await app.keyboard.press("tab"); };

describe("Calendar", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Calendar" } }, clock: {} });
    await app.waitFor("label:/./");
  });

  test("role, label and keyboard: Tab passes the arrows and toggles to the days, arrows move, Return picks", async () => {
    const app = await open("./dates.tsx", opts("Calendar"));
    await app.waitFor("role:group[Session]");
    await tabs(app, 5);
    await app.keyboard.press("right");
    await app.keyboard.press("enter");
    await app.waitFor('text:day="2026-12-06"');
  });

  test("days before the first allowed one take no pick", async () => {
    const app = await open("./dates.tsx", opts("Calendar"));
    await app.waitFor("role:group[Session]");
    await tabs(app, 5);
    for (let i = 0; i < 3; i++) await app.keyboard.press("left");
    await app.keyboard.press("enter");
    await app.waitFor('text:day="2026-12-02"');
    await app.keyboard.press("left");
    await app.keyboard.press("enter");
    await app.wait(300);
    await app.waitFor('text:day="2026-12-02"');
  });
});
