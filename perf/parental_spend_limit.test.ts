import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2164 ParentalSpendLimit: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2164" } });
  await measure(app, "2164 ParentalSpendLimit theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
