import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2217 CalibrationRecord: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2217" } });
  await measure(app, "2217 CalibrationRecord mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2217 CALIBRATIONRECORD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
