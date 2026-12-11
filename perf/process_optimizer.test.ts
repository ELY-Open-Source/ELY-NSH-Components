import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2290 ProcessOptimizer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2290" } });
  await measure(app, "2290 ProcessOptimizer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2290 PROCESSOPTIMIZER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
