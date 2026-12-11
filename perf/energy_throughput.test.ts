import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2350 EnergyThroughput: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2350" } });
  await measure(app, "2350 EnergyThroughput mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2350 ENERGYTHROUGHPUT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
