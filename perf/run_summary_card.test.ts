import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2561 RunSummaryCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2561" } });
  await measure(app, "2561 RunSummaryCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2561 RUNSUMMARYCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
