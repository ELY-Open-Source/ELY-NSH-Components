import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2164 ParentalSpendLimit: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2164" } });
  await measure(app, "2164 ParentalSpendLimit mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2164 PARENTALSPENDLIMIT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
