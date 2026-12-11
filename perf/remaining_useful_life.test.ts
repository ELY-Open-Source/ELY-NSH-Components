import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2213 RemainingUsefulLife: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2213" } });
  await measure(app, "2213 RemainingUsefulLife mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2213 REMAININGUSEFULLIFE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
