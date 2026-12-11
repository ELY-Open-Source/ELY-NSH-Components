import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0729 WavePlanningBoard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0729" } });
  await measure(app, "0729 WavePlanningBoard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0729 WAVEPLANNINGBOARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
