import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0944 PronunciationPractice: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0944" } });
  await measure(app, "0944 PronunciationPractice theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
