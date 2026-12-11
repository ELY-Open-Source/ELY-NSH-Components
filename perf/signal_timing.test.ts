import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2471 SignalTiming: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2471" } });
  await measure(app, "2471 SignalTiming mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2471 SIGNALTIMING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
