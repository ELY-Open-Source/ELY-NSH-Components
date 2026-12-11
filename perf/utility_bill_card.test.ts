import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0538 UtilityBillCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0538" } });
  await measure(app, "0538 UtilityBillCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0538 UTILITYBILLCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
