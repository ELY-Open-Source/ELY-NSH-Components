import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2418 ApplicationTracker: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2418" } });
  await measure(app, "2418 ApplicationTracker mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2418 APPLICATIONTRACKER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
