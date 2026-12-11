import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0785 DeliveryAttemptForm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0785" } });
  await measure(app, "0785 DeliveryAttemptForm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0785 DELIVERYATTEMPTFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
