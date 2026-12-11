import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1503 ColorTempSlider: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1503" } });
  await measure(app, "1503 ColorTempSlider mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1503 COLORTEMPSLIDER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
