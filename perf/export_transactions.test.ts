import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0493 ExportTransactions: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0493" } });
  await measure(app, "0493 ExportTransactions mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0493 EXPORTTRANSACTIONS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
