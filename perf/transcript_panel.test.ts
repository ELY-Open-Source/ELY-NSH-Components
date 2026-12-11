import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1479 TranscriptPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1479" } });
  await measure(app, "1479 TranscriptPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1479 TRANSCRIPTPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
