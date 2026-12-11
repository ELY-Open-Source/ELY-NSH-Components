import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1928 ActiveSpeakerHighlight: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1928" } });
  await measure(app, "1928 ActiveSpeakerHighlight mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1928 ACTIVESPEAKERHIGHLIGHT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
