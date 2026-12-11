import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1657 PodcastPlayer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1657" } });
  await measure(app, "1657 PodcastPlayer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1657 PODCASTPLAYER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
