import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0036 Cascader: walks to a unit, then reopens on its rack", async () => {
  const app = await open("../App.tsx", { storage: { page: "0036" } });
  await app.press("0036 CASCADER");
  await measure(app, "0036 Cascader choose", async () => {
    await app.press("label:HARDWARE UNIT >> nth=0");
    await app.press("label:LAB NORTH");
    await app.press("label:RACK A2");
    await app.press("label:UNIT 03");
    for (let i = 0; i < 4; i++) {
      await app.press("label:HARDWARE UNIT >> nth=0");
      await app.press("label:UNIT 01");
      await app.press("label:HARDWARE UNIT >> nth=0");
      await app.press("label:UNIT 02");
      await app.wait(100);
    }
  });
}, 60_000);
