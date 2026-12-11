import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0649 ShipmentTracker: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0649" } });
  await measure(app, "0649 ShipmentTracker mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0649 SHIPMENTTRACKER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
