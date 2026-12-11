import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0093 Thumbnail: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0093" } });
  await measure(app, "0093 Thumbnail mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0093 THUMBNAIL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
