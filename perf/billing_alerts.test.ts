import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1118 BillingAlerts: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1118" } });
  await measure(app, "1118 BillingAlerts mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1118 BILLINGALERTS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
