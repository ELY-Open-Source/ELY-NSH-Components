import { describe, open, test } from "nsh/test";

const opts = (only: string) => ({ platform: "macos" as const, width: 900, height: 1400, host: { params: { only } } });
const tabs = async (app: any, n: number) => { for (let i = 0; i < n; i++) await app.keyboard.press("tab"); };

describe("YearPicker", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "YearPicker" } } });
    await app.waitFor("label:/./");
  });

  test("role, label and keyboard: a page of twelve years, arrows move and pick", async () => {
    const app = await open("./dates.tsx", opts("YearPicker"));
    await app.waitFor("text:2016 – 2027");
    await tabs(app, 3);
    await app.keyboard.press("right");
    await app.waitFor('text:year="2027"');
    await app.press("label:Next years");
    await app.waitFor("text:2028 – 2039");
  });
});
