import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1781 DepositHold: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1781" } });
  await measure(app, "1781 DepositHold mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1781 DEPOSITHOLD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
