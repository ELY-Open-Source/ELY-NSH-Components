import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0655 InvoiceDownload: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0655" } });
  await measure(app, "0655 InvoiceDownload theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
