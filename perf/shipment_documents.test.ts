import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0714 ShipmentDocuments: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0714" } });
  await measure(app, "0714 ShipmentDocuments mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0714 SHIPMENTDOCUMENTS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
