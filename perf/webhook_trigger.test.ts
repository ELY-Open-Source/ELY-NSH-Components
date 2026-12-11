import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2616 WebhookTrigger: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2616" } });
  await measure(app, "2616 WebhookTrigger mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2616 WEBHOOKTRIGGER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
