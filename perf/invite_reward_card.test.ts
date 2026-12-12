import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0470 InviteRewardCard: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0470" } });
  await measure(app, "0470 InviteRewardCard theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
