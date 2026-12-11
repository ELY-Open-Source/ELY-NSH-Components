import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1567 HumidityGauge: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1567" } });
  await measure(app, "1567 HumidityGauge mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1567 HUMIDITYGAUGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
