import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0176 SegmentedNav: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0176" } });
  await measure(app, "0176 SegmentedNav mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0176 SEGMENTEDNAV");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
