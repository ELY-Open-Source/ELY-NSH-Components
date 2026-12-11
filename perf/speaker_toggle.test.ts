import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1924 SpeakerToggle: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1924" } });
  await measure(app, "1924 SpeakerToggle mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1924 SPEAKERTOGGLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
