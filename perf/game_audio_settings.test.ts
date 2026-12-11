import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2097 GameAudioSettings: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2097" } });
  await measure(app, "2097 GameAudioSettings mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2097 GAMEAUDIOSETTINGS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
