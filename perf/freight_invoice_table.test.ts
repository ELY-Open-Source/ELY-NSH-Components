import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0802 FreightInvoiceTable: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0802" } });
  await measure(app, "0802 FreightInvoiceTable mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0802 FREIGHTINVOICETABLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
