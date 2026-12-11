import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0677 NewsletterSignup: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0677" } });
  await measure(app, "0677 NewsletterSignup mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0677 NEWSLETTERSIGNUP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
