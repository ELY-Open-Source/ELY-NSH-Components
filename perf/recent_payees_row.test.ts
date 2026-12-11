import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0490 RecentPayeesRow: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0490" } });
  await measure(app, "0490 RecentPayeesRow mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0490 RECENTPAYEESROW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
