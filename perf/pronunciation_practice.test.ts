import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0944 PronunciationPractice: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0944" } });
  await measure(app, "0944 PronunciationPractice mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0944 PRONUNCIATIONPRACTICE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
