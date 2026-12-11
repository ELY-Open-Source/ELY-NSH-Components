import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1633 EnergyConsumption: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1633" } });
  await measure(app, "1633 EnergyConsumption mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1633 ENERGYCONSUMPTION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
