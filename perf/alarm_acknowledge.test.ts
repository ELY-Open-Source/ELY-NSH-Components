import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2263 AlarmAcknowledge: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2263" } });
  await measure(app, "2263 AlarmAcknowledge mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2263 ALARMACKNOWLEDGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
