import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1975 NewsletterCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1975" } });
  await measure(app, "1975 NewsletterCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1975 NEWSLETTERCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
