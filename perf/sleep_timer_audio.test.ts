import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2001 SleepTimerAudio: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2001" } });
  await measure(app, "2001 SleepTimerAudio mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2001 SLEEPTIMERAUDIO");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
