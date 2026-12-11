import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2247 NonconformanceReport: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2247" } });
  await measure(app, "2247 NonconformanceReport mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2247 NONCONFORMANCEREPORT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
