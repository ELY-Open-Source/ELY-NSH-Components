import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2233 WipTracker: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2233" } });
  await measure(app, "2233 WipTracker mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2233 WIPTRACKER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
