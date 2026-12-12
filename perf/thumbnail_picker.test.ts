import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2015 ThumbnailPicker: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2015" } });
  await measure(app, "2015 ThumbnailPicker theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
