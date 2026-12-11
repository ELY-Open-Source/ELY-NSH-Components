import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0745 ExpiryTracker: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0745" } });
  await measure(app, "0745 ExpiryTracker mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0745 EXPIRYTRACKER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
