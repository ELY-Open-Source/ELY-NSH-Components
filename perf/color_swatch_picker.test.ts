import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0039 ColorSwatchPicker: moves the frame", async () => {
  const app = await open("../App.tsx", { storage: { page: "0039" } });
  await app.press("0039 COLORSWATCHPICKER");
  await measure(app, "0039 ColorSwatchPicker choose", async () => {
    for (let i = 0; i < 4; i++) {
      await app.press("label:TRACE 3 >> nth=0");
      await app.press("label:ACCENT >> nth=0");
      await app.wait(100);
    }
  });
}, 60_000);
