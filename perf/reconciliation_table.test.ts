import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0544 ReconciliationTable: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0544" } });
  await measure(app, "0544 ReconciliationTable mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0544 RECONCILIATIONTABLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
