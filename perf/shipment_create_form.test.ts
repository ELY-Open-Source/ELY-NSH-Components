import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0703 ShipmentCreateForm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0703" } });
  await measure(app, "0703 ShipmentCreateForm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0703 SHIPMENTCREATEFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
