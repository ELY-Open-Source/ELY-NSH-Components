import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0591 ProductGallery: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0591" } });
  await measure(app, "0591 ProductGallery mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0591 PRODUCTGALLERY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
