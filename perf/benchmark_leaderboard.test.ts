import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2602 BenchmarkLeaderboard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2602" } });
  await measure(app, "2602 BenchmarkLeaderboard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2602 BENCHMARKLEADERBOARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
