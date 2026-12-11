import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0328 SignalBars: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0328" } });
  await measure(app, "0328 SignalBars mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0328 SIGNALBARS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
