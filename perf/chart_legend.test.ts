import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0229 ChartLegend: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0229" } });
  await measure(app, "0229 ChartLegend mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0229 CHARTLEGEND");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
