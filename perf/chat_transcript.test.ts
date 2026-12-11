import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2527 ChatTranscript: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2527" } });
  await measure(app, "2527 ChatTranscript mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2527 CHATTRANSCRIPT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
