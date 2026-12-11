import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1935 Voicemail: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1935" } });
  await measure(app, "1935 Voicemail mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1935 VOICEMAIL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
