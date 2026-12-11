import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2049 ChurnSurvey: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2049" } });
  await measure(app, "2049 ChurnSurvey mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2049 CHURNSURVEY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
