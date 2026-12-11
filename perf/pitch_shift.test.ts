import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1341 PitchShift: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1341" } });
  await measure(app, "1341 PitchShift mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1341 PITCHSHIFT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
