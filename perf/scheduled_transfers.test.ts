import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0499 ScheduledTransfers: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0499" } });
  await measure(app, "0499 ScheduledTransfers mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0499 SCHEDULEDTRANSFERS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
