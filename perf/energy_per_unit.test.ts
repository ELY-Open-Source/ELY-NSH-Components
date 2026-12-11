import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2287 EnergyPerUnit: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2287" } });
  await measure(app, "2287 EnergyPerUnit mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2287 ENERGYPERUNIT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
