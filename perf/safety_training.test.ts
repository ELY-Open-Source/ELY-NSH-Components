import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2279 SafetyTraining: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2279" } });
  await measure(app, "2279 SafetyTraining mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2279 SAFETYTRAINING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
