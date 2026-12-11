import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2008 LiveAudioRoom: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2008" } });
  await measure(app, "2008 LiveAudioRoom mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2008 LIVEAUDIOROOM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
