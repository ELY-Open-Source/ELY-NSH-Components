import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1998 PlaybackChapters: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1998" } });
  await measure(app, "1998 PlaybackChapters mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1998 PLAYBACKCHAPTERS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
