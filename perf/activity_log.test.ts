import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0279 ActivityLog: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0279" } });
  await measure(app, "0279 ActivityLog mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0279 ACTIVITYLOG");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
