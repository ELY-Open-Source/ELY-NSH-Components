import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0415 PerformanceAttribution: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0415" } });
  await measure(app, "0415 PerformanceAttribution mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0415 PERFORMANCEATTRIBUTION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
