import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2015 ThumbnailPicker: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2015" } });
  await measure(app, "2015 ThumbnailPicker mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2015 THUMBNAILPICKER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
