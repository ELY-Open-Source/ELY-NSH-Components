import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1390 ClipThumbnailStrip: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1390" } });
  await measure(app, "1390 ClipThumbnailStrip theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
