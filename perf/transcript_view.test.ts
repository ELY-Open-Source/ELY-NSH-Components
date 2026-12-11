import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1014 TranscriptView: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1014" } });
  await measure(app, "1014 TranscriptView mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1014 TRANSCRIPTVIEW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
