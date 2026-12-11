import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0317 SegmentDisplay: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0317" } });
  await measure(app, "0317 SegmentDisplay mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0317 SEGMENTDISPLAY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
