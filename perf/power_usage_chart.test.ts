import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1559 PowerUsageChart: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1559" } });
  await measure(app, "1559 PowerUsageChart mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1559 POWERUSAGECHART");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
