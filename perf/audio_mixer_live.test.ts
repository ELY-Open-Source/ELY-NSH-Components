import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1487 AudioMixerLive: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1487" } });
  await measure(app, "1487 AudioMixerLive mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1487 AUDIOMIXERLIVE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
