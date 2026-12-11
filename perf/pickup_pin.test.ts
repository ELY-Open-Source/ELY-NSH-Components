import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1729 PickupPin: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1729" } });
  await measure(app, "1729 PickupPin mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1729 PICKUPPIN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
