import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2372 RiskLimitsEnergy: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2372" } });
  await measure(app, "2372 RiskLimitsEnergy mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2372 RISKLIMITSENERGY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
