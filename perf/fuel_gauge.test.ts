import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1619 FuelGauge: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1619" } });
  await measure(app, "1619 FuelGauge mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1619 FUELGAUGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
