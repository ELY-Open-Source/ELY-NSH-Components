import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1068 TrendPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1068" } });
  await measure(app, "1068 TrendPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1068 TRENDPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
