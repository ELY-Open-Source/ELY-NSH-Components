import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0625 BarcodeScanSearch: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0625" } });
  await measure(app, "0625 BarcodeScanSearch mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0625 BARCODESCANSEARCH");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
