import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1504 RgbLightPicker: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1504" } });
  await measure(app, "1504 RgbLightPicker mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1504 RGBLIGHTPICKER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
