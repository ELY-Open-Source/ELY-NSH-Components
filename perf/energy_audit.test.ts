import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2385 EnergyAudit: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2385" } });
  await measure(app, "2385 EnergyAudit mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2385 ENERGYAUDIT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
