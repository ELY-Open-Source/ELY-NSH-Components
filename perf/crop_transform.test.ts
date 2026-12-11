import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1424 CropTransform: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1424" } });
  await measure(app, "1424 CropTransform mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1424 CROPTRANSFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
