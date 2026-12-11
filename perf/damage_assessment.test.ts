import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2469 DamageAssessment: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2469" } });
  await measure(app, "2469 DamageAssessment mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2469 DAMAGEASSESSMENT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
