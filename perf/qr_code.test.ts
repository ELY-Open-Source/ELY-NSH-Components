import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0094 QrCode: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0094" } });
  await measure(app, "0094 QrCode mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0094 QRCODE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
