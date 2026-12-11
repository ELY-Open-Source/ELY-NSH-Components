import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0034 ChipSelect: latches and releases chips", async () => {
  const app = await open("../App.tsx", { storage: { page: "0034" } });
  await app.press("0034 CHIPSELECT");
  await measure(app, "0034 ChipSelect toggle", async () => {
    for (let i = 0; i < 4; i++) {
      await app.press("label:LFO >> nth=0");
      await app.press("label:FX >> nth=0");
      await app.press("label:LFO >> nth=0");
      await app.press("label:FX >> nth=0");
      await app.wait(100);
    }
  });
}, 60_000);
