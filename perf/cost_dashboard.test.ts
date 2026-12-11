import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2622 CostDashboard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2622" } });
  await measure(app, "2622 CostDashboard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2622 COSTDASHBOARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
