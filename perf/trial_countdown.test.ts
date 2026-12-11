import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1114 TrialCountdown: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1114" } });
  await measure(app, "1114 TrialCountdown mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1114 TRIALCOUNTDOWN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
