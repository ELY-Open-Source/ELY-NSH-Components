import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0470 InviteRewardCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0470" } });
  await measure(app, "0470 InviteRewardCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0470 INVITEREWARDCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
