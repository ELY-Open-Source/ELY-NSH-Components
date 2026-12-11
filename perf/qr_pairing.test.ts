import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1598 QrPairing: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1598" } });
  await measure(app, "1598 QrPairing mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1598 QRPAIRING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
