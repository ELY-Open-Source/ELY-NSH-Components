import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0520 CardActivationFlow: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0520" } });
  await measure(app, "0520 CardActivationFlow mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0520 CARDACTIVATIONFLOW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
