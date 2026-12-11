import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1375 PlaylistHeader: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1375" } });
  await measure(app, "1375 PlaylistHeader mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1375 PLAYLISTHEADER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
