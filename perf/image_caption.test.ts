import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1961 ImageCaption: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1961" } });
  await measure(app, "1961 ImageCaption mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1961 IMAGECAPTION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
