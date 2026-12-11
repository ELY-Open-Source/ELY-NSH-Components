import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1926 CameraFlip: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1926" } });
  await measure(app, "1926 CameraFlip mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1926 CAMERAFLIP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
