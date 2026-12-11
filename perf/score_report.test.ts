import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0982 ScoreReport: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0982" } });
  await measure(app, "0982 ScoreReport mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0982 SCOREREPORT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
