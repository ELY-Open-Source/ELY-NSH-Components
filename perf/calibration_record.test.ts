import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2217 CalibrationRecord: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2217" } });
  await measure(app, "2217 CalibrationRecord theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
