import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1505 ThermostatDial: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1505" } });
  await measure(app, "1505 ThermostatDial mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1505 THERMOSTATDIAL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
