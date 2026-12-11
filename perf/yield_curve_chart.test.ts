import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0434 YieldCurveChart: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0434" } });
  await measure(app, "0434 YieldCurveChart mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0434 YIELDCURVECHART");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
