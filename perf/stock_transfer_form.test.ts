import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0748 StockTransferForm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0748" } });
  await measure(app, "0748 StockTransferForm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0748 STOCKTRANSFERFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
