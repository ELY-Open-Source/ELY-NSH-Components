import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1504 RgbLightPicker: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1504" } });
  await measure(app, "1504 RgbLightPicker theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
