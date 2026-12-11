import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1995 PodcastCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1995" } });
  await measure(app, "1995 PodcastCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1995 PODCASTCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
