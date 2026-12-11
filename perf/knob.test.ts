import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0301 Knob: drags up and down", async () => {
  const app = await open("../App.tsx", { storage: { page: "0301" } });
  await app.press("0301 KNOB");
  await measure(app, "0301 Knob drag", async () => {
    for (let i = 0; i < 6; i++) {
      await app.drag("label:GAIN >> nth=0", { y: -96 });
      await app.drag("label:GAIN >> nth=0", { y: 96 });
    }
  });
}, 60_000);
