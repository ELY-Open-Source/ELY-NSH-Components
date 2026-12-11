import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0033 SegmentedControl: slides the block", async () => {
  const app = await open("../App.tsx", { storage: { page: "0033" } });
  await app.press("0033 SEGMENTEDCONTROL");
  await measure(app, "0033 SegmentedControl slide", async () => {
    for (let i = 0; i < 4; i++) {
      await app.press("label:8X >> nth=0");
      await app.press("label:1X >> nth=0");
      await app.press("label:SPEC >> nth=0");
      await app.press("label:WAVE >> nth=0");
      await app.wait(100);
    }
  });
}, 60_000);
