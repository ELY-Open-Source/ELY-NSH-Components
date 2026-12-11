import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2395 ProductionCurve: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2395" } });
  await measure(app, "2395 ProductionCurve mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2395 PRODUCTIONCURVE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
