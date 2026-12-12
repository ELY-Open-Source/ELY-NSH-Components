import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2284 WaterTreatment: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2284" } });
  await measure(app, "2284 WaterTreatment theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
