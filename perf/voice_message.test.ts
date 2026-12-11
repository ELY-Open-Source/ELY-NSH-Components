import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1848 VoiceMessage: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1848" } });
  await measure(app, "1848 VoiceMessage mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1848 VOICEMESSAGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
