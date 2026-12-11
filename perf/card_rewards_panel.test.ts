import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0522 CardRewardsPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0522" } });
  await measure(app, "0522 CardRewardsPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0522 CARDREWARDSPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
