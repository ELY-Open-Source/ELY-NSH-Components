import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1436 SearchByTranscript: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1436" } });
  await measure(app, "1436 SearchByTranscript mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1436 SEARCHBYTRANSCRIPT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
