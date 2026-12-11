import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1379 SleepTimer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1379" } });
  await measure(app, "1379 SleepTimer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1379 SLEEPTIMER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
