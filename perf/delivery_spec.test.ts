import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1474 DeliverySpec: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1474" } });
  await measure(app, "1474 DeliverySpec mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1474 DELIVERYSPEC");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
