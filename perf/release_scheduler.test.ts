import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1385 ReleaseScheduler: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1385" } });
  await measure(app, "1385 ReleaseScheduler mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1385 RELEASESCHEDULER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
