import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0753 DemandForecastChart: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0753" } });
  await measure(app, "0753 DemandForecastChart theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
