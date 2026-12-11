import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0424 ValuationMetrics: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0424" } });
  await measure(app, "0424 ValuationMetrics mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0424 VALUATIONMETRICS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
