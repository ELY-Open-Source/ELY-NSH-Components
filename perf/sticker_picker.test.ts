import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1858 StickerPicker: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1858" } });
  await measure(app, "1858 StickerPicker theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
