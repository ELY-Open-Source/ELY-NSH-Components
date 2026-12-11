import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0943 VocabularyCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0943" } });
  await measure(app, "0943 VocabularyCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0943 VOCABULARYCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
