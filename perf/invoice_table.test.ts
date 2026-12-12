import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1110 InvoiceTable: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1110" } });
  await measure(app, "1110 InvoiceTable theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
