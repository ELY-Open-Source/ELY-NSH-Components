import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1703 RangeEstimator: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1703" } });
  await measure(app, "1703 RangeEstimator mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1703 RANGEESTIMATOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
