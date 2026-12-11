import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2368 ForecastErrorChart: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2368" } });
  await measure(app, "2368 ForecastErrorChart mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2368 FORECASTERRORCHART");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
