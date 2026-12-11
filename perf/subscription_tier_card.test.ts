import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0466 SubscriptionTierCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0466" } });
  await measure(app, "0466 SubscriptionTierCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0466 SUBSCRIPTIONTIERCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
