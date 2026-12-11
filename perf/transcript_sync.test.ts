import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2003 TranscriptSync: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2003" } });
  await measure(app, "2003 TranscriptSync mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2003 TRANSCRIPTSYNC");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
