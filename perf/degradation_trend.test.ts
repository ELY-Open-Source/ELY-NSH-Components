import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2331 DegradationTrend: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2331" } });
  await measure(app, "2331 DegradationTrend mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2331 DEGRADATIONTREND");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
