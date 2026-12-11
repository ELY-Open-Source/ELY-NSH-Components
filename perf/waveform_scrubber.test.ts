import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2010 WaveformScrubber: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2010" } });
  await measure(app, "2010 WaveformScrubber mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2010 WAVEFORMSCRUBBER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
