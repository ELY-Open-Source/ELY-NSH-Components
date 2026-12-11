import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0799 CostPerShipment: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0799" } });
  await measure(app, "0799 CostPerShipment mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0799 COSTPERSHIPMENT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
