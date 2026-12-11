import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0818 HealthSummaryCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0818" } });
  await measure(app, "0818 HealthSummaryCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0818 HEALTHSUMMARYCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
