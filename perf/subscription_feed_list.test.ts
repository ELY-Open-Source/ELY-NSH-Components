import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2012 SubscriptionFeedList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2012" } });
  await measure(app, "2012 SubscriptionFeedList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2012 SUBSCRIPTIONFEEDLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
