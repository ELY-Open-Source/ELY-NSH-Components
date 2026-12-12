import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1928 ActiveSpeakerHighlight: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1928" } });
  await measure(app, "1928 ActiveSpeakerHighlight theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
