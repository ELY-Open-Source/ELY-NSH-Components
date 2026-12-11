import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1124 NotificationSettings: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1124" } });
  await measure(app, "1124 NotificationSettings mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1124 NOTIFICATIONSETTINGS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
