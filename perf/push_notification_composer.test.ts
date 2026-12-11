import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2060 PushNotificationComposer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2060" } });
  await measure(app, "2060 PushNotificationComposer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2060 PUSHNOTIFICATIONCOMPOSER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
