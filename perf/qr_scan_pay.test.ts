import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0506 QrScanPay: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0506" } });
  await measure(app, "0506 QrScanPay mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0506 QRSCANPAY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
