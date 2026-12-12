import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1540 CameraGrid: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1540" } });
  await measure(app, "1540 CameraGrid theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
