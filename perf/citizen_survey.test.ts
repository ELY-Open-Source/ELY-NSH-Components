import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2524 CitizenSurvey: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2524" } });
  await measure(app, "2524 CitizenSurvey mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2524 CITIZENSURVEY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
