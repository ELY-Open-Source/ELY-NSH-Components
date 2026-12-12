import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0650 DeliveryTimeline: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0650" } });
  await measure(app, "0650 DeliveryTimeline theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
