import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0849 ReferralCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0849" } });
  await measure(app, "0849 ReferralCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0849 REFERRALCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
