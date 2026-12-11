import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1536 VoiceAssistantBar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1536" } });
  await measure(app, "1536 VoiceAssistantBar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1536 VOICEASSISTANTBAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
