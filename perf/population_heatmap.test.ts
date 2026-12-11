import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2435 PopulationHeatmap: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2435" } });
  await measure(app, "2435 PopulationHeatmap mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2435 POPULATIONHEATMAP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
