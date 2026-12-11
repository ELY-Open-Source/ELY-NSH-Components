import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1602 SignalStrength: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1602" } });
  await measure(app, "1602 SignalStrength mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1602 SIGNALSTRENGTH");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
