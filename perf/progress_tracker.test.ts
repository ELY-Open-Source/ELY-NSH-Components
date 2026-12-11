import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0936 ProgressTracker: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0936" } });
  await measure(app, "0936 ProgressTracker mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0936 PROGRESSTRACKER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
