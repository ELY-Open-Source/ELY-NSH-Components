import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2002 DownloadEpisode: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2002" } });
  await measure(app, "2002 DownloadEpisode mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2002 DOWNLOADEPISODE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
