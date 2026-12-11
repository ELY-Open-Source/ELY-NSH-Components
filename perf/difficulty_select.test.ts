import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2102 DifficultySelect: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2102" } });
  await measure(app, "2102 DifficultySelect mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2102 DIFFICULTYSELECT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
