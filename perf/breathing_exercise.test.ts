import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0924 BreathingExercise: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0924" } });
  await measure(app, "0924 BreathingExercise mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0924 BREATHINGEXERCISE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
