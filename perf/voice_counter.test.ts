import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1329 VoiceCounter: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1329" } });
  await measure(app, "1329 VoiceCounter mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1329 VOICECOUNTER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
