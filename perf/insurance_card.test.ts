import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0825 InsuranceCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0825" } });
  await measure(app, "0825 InsuranceCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0825 INSURANCECARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
