import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0548 ReceiptPrintPreview: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0548" } });
  await measure(app, "0548 ReceiptPrintPreview mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0548 RECEIPTPRINTPREVIEW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
