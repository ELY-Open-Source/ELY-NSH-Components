import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2045 PayoutDashboard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2045" } });
  await measure(app, "2045 PayoutDashboard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2045 PAYOUTDASHBOARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
