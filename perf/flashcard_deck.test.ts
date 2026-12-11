import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0941 FlashcardDeck: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0941" } });
  await measure(app, "0941 FlashcardDeck mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0941 FLASHCARDDECK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
