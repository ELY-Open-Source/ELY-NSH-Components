import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0805 ClaimTracker: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0805" } });
  await measure(app, "0805 ClaimTracker mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0805 CLAIMTRACKER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
