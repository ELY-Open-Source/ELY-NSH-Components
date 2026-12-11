import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0472 NotificationPreferences: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0472" } });
  await measure(app, "0472 NotificationPreferences mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0472 NOTIFICATIONPREFERENCES");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
