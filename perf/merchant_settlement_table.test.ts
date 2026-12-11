import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0539 MerchantSettlementTable: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0539" } });
  await measure(app, "0539 MerchantSettlementTable mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0539 MERCHANTSETTLEMENTTABLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
