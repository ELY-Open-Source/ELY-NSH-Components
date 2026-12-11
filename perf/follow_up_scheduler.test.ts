import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0854 FollowUpScheduler: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0854" } });
  await measure(app, "0854 FollowUpScheduler mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0854 FOLLOWUPSCHEDULER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
