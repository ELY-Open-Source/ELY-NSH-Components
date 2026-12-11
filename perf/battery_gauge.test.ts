import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0327 BatteryGauge: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0327" } });
  await measure(app, "0327 BatteryGauge mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0327 BATTERYGAUGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
