import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1036 ScoreDistribution: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1036" } });
  await measure(app, "1036 ScoreDistribution mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1036 SCOREDISTRIBUTION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
