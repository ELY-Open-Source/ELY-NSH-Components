import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2368 ForecastErrorChart: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2368" } });
  await measure(app, "2368 ForecastErrorChart theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
