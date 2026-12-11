import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1370 LyricsView: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1370" } });
  await measure(app, "1370 LyricsView mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1370 LYRICSVIEW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
