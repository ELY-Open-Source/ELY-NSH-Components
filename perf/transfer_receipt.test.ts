import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0498 TransferReceipt: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0498" } });
  await measure(app, "0498 TransferReceipt mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0498 TRANSFERRECEIPT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
