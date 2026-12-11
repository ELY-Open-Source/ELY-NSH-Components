import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0664 DeliveryRatingPrompt: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0664" } });
  await measure(app, "0664 DeliveryRatingPrompt mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0664 DELIVERYRATINGPROMPT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
