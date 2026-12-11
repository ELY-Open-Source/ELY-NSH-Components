import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0671 ReferralInvite: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0671" } });
  await measure(app, "0671 ReferralInvite mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0671 REFERRALINVITE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
