import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1028 StreakCounter: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1028" } });
  await measure(app, "1028 StreakCounter mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1028 STREAKCOUNTER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
