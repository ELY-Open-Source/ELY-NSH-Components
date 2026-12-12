import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1030 Leaderboard: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1030" } });
  await measure(app, "1030 Leaderboard theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
