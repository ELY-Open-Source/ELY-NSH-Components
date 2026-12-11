import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1144 NpsSurvey: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1144" } });
  await measure(app, "1144 NpsSurvey mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1144 NPSSURVEY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
