import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0663 SubscriptionOrderCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0663" } });
  await measure(app, "0663 SubscriptionOrderCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0663 SUBSCRIPTIONORDERCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
