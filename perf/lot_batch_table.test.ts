import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0743 LotBatchTable: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0743" } });
  await measure(app, "0743 LotBatchTable mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0743 LOTBATCHTABLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
