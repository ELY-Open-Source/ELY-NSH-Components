import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2372 RiskLimitsEnergy: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2372" } });
  await measure(app, "2372 RiskLimitsEnergy theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
