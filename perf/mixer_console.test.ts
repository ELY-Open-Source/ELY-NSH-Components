import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1292 MixerConsole: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1292" } });
  await measure(app, "1292 MixerConsole mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1292 MIXERCONSOLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
