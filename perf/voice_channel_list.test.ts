import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1916 VoiceChannelList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1916" } });
  await measure(app, "1916 VoiceChannelList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1916 VOICECHANNELLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
