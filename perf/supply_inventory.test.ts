import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2462 SupplyInventory: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2462" } });
  await measure(app, "2462 SupplyInventory theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
