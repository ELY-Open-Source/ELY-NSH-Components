import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0685 SalesOverviewChart: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0685" } });
  await measure(app, "0685 SalesOverviewChart mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0685 SALESOVERVIEWCHART");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
