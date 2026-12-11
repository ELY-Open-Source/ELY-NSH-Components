import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2288 PeakShaving: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2288" } });
  await measure(app, "2288 PeakShaving mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2288 PEAKSHAVING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
