import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0370 IndicatorPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0370" } });
  await measure(app, "0370 IndicatorPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0370 INDICATORPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
