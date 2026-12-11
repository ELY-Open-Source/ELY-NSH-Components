import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0791 RedirectDeliveryForm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0791" } });
  await measure(app, "0791 RedirectDeliveryForm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0791 REDIRECTDELIVERYFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
