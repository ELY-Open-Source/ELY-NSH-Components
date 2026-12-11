import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1102 PricingTable: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1102" } });
  await measure(app, "1102 PricingTable mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1102 PRICINGTABLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
