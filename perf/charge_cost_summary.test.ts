import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1700 ChargeCostSummary: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1700" } });
  await measure(app, "1700 ChargeCostSummary mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1700 CHARGECOSTSUMMARY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
