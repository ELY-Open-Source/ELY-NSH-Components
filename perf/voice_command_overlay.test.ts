import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1668 VoiceCommandOverlay: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1668" } });
  await measure(app, "1668 VoiceCommandOverlay mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1668 VOICECOMMANDOVERLAY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
