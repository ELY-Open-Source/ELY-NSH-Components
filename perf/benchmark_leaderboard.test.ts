import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2602 BenchmarkLeaderboard: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2602" } });
  await measure(app, "2602 BenchmarkLeaderboard theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
