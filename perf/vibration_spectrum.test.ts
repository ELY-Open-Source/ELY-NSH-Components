import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2211 VibrationSpectrum: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2211" } });
  await measure(app, "2211 VibrationSpectrum theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
