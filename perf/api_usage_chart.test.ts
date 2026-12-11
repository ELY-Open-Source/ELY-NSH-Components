import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1130 ApiUsageChart: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1130" } });
  await measure(app, "1130 ApiUsageChart mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1130 APIUSAGECHART");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
