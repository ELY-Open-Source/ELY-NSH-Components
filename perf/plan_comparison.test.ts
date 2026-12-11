import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1103 PlanComparison: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1103" } });
  await measure(app, "1103 PlanComparison mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1103 PLANCOMPARISON");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
