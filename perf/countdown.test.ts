import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0210 Countdown: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0210" } });
  await measure(app, "0210 Countdown mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0210 COUNTDOWN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
