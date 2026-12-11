import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1113 CreditBalance: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1113" } });
  await measure(app, "1113 CreditBalance mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1113 CREDITBALANCE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
