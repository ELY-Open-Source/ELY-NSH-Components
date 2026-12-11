import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0717 PickupScheduler: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0717" } });
  await measure(app, "0717 PickupScheduler mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0717 PICKUPSCHEDULER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
