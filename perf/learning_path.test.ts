import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0949 LearningPath: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0949" } });
  await measure(app, "0949 LearningPath mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0949 LEARNINGPATH");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
