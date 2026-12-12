import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1252 TerraformPlanDiff: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1252" } });
  await measure(app, "1252 TerraformPlanDiff theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
