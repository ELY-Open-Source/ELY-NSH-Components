import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2167 TilePalette: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2167" } });
  await measure(app, "2167 TilePalette mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2167 TILEPALETTE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
