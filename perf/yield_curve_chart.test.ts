import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0434 YieldCurveChart: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0434" } });
  await measure(app, "0434 YieldCurveChart theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
