import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0640 GuestCheckoutForm: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0640" } });
  await measure(app, "0640 GuestCheckoutForm theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
