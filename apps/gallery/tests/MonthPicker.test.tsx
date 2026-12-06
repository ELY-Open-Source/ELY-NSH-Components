import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });
const tabs = async (app: any, n: number) => { for (let i = 0; i < n; i++) await app.keyboard.press("tab"); };

describe("MonthPicker", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "MonthPicker" } } });
    await app.waitFor("label:/./");
  });

  test("role, label and keyboard: the months are one stop, arrows move and pick, the arrows above turn the year", async () => {
    const app = await open("./dates.tsx", opts("MonthPicker"));
    await app.waitFor("role:group[Billing]");
    await tabs(app, 3);
    await app.keyboard.press("left");
    await app.waitFor('text:month="2026-11"');
    await app.press("label:Next year");
    await app.waitFor("text:2027");
  });
});
