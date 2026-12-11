import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1407 CurvesPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1407" } });
  await measure(app, "1407 CurvesPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1407 CURVESPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
