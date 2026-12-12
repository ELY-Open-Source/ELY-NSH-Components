import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1657 PodcastPlayer: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1657" } });
  await measure(app, "1657 PodcastPlayer theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
