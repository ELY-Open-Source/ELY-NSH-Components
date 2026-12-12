import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1924 SpeakerToggle: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1924" } });
  await measure(app, "1924 SpeakerToggle theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
