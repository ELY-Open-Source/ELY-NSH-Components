import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1384 CoverArtUpload: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1384" } });
  await measure(app, "1384 CoverArtUpload mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1384 COVERARTUPLOAD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
