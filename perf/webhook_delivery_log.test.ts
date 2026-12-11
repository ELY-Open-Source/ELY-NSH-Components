import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1129 WebhookDeliveryLog: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1129" } });
  await measure(app, "1129 WebhookDeliveryLog mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1129 WEBHOOKDELIVERYLOG");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
