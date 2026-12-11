import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1247 CostExplorer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1247" } });
  await measure(app, "1247 CostExplorer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1247 COSTEXPLORER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
