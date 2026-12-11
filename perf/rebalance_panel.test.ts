import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0410 RebalancePanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0410" } });
  await measure(app, "0410 RebalancePanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0410 REBALANCEPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
