import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1781 DepositHold: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1781" } });
  await measure(app, "1781 DepositHold theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
