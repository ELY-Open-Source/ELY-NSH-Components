import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1743 RideReceipt: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1743" } });
  await measure(app, "1743 RideReceipt mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1743 RIDERECEIPT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
