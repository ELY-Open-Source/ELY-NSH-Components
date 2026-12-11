import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1838 LoyaltyPrograms: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1838" } });
  await measure(app, "1838 LoyaltyPrograms mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1838 LOYALTYPROGRAMS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
