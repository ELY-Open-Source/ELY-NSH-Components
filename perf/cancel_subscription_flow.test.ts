import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1107 CancelSubscriptionFlow: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1107" } });
  await measure(app, "1107 CancelSubscriptionFlow mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1107 CANCELSUBSCRIPTIONFLOW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
