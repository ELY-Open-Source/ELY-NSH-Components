import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0188 Lightbox: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0188" } });
  await measure(app, "0188 Lightbox mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0188 LIGHTBOX");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
