import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2037 PaidPostLock: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2037" } });
  await measure(app, "2037 PaidPostLock mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2037 PAIDPOSTLOCK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
