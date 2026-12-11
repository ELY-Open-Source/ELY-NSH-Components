import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0650 DeliveryTimeline: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0650" } });
  await measure(app, "0650 DeliveryTimeline mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0650 DELIVERYTIMELINE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
