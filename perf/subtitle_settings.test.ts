import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2100 SubtitleSettings: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2100" } });
  await measure(app, "2100 SubtitleSettings mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2100 SUBTITLESETTINGS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
