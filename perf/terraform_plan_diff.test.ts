import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1252 TerraformPlanDiff: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1252" } });
  await measure(app, "1252 TerraformPlanDiff mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1252 TERRAFORMPLANDIFF");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
