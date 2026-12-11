import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0721 BulkShipmentUpload: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0721" } });
  await measure(app, "0721 BulkShipmentUpload mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0721 BULKSHIPMENTUPLOAD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
