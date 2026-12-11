import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1128 WebhookManager: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1128" } });
  await measure(app, "1128 WebhookManager mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1128 WEBHOOKMANAGER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
