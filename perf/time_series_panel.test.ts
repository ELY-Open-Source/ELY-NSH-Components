import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1198 TimeSeriesPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1198" } });
  await measure(app, "1198 TimeSeriesPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1198 TIMESERIESPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
