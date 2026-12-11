import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0917 WeightTrend: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0917" } });
  await measure(app, "0917 WeightTrend mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0917 WEIGHTTREND");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
