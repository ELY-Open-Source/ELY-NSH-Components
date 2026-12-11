import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0781 DeliveryNavigation: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0781" } });
  await measure(app, "0781 DeliveryNavigation mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0781 DELIVERYNAVIGATION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
