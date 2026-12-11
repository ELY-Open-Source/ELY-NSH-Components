import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2138 VoiceChatIndicator: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2138" } });
  await measure(app, "2138 VoiceChatIndicator mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2138 VOICECHATINDICATOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
