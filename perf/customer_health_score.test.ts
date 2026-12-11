import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1153 CustomerHealthScore: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1153" } });
  await measure(app, "1153 CustomerHealthScore mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1153 CUSTOMERHEALTHSCORE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
