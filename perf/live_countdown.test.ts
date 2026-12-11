import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1497 LiveCountdown: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1497" } });
  await measure(app, "1497 LiveCountdown mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1497 LIVECOUNTDOWN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
