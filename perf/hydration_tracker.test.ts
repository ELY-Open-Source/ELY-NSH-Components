import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0920 HydrationTracker: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0920" } });
  await measure(app, "0920 HydrationTracker mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0920 HYDRATIONTRACKER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
