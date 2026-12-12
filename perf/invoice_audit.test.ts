import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0803 InvoiceAudit: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0803" } });
  await measure(app, "0803 InvoiceAudit theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
