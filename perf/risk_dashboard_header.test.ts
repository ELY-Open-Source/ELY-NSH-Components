import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0437 RiskDashboardHeader: mounts and switches themes", async () => {
  const app = await open("../App.tsx");
  await measure(app, "0437 RiskDashboardHeader mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0437 RISKDASHBOARDHEADER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
