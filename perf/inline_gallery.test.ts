import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1962 InlineGallery: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1962" } });
  await measure(app, "1962 InlineGallery mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1962 INLINEGALLERY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
