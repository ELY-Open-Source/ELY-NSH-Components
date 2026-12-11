import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0987 PracticeGenerator: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0987" } });
  await measure(app, "0987 PracticeGenerator mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0987 PRACTICEGENERATOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
