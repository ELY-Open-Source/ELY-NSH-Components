import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0640 GuestCheckoutForm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0640" } });
  await measure(app, "0640 GuestCheckoutForm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0640 GUESTCHECKOUTFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
