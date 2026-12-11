import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0558 EarlyRepaymentForm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0558" } });
  await measure(app, "0558 EarlyRepaymentForm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0558 EARLYREPAYMENTFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
