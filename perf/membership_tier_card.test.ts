import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0670 MembershipTierCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0670" } });
  await measure(app, "0670 MembershipTierCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0670 MEMBERSHIPTIERCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
