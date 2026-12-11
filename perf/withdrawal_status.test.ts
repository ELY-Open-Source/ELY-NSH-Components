import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0459 WithdrawalStatus: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0459" } });
  await measure(app, "0459 WithdrawalStatus mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0459 WITHDRAWALSTATUS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
