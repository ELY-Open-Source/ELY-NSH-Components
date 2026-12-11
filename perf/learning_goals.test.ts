import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1037 LearningGoals: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1037" } });
  await measure(app, "1037 LearningGoals mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1037 LEARNINGGOALS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
