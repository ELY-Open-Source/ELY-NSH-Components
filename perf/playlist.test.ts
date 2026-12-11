import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0234 Playlist: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0234" } });
  await measure(app, "0234 Playlist mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0234 PLAYLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
