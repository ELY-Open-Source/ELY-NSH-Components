import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2590 ScoreMatrix: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2590" } });
  await measure(app, "2590 ScoreMatrix mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2590 SCOREMATRIX");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
