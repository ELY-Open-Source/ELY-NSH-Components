import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1280 TempoTrack: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1280" } });
  await measure(app, "1280 TempoTrack mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1280 TEMPOTRACK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
