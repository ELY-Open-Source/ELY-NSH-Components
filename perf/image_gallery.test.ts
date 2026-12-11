import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0236 ImageGallery: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0236" } });
  await measure(app, "0236 ImageGallery mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0236 IMAGEGALLERY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
