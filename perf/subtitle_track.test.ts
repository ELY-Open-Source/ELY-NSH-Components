import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0241 SubtitleTrack: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0241" } });
  await measure(app, "0241 SubtitleTrack theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
