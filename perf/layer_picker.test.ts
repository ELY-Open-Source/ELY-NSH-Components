import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1822 LayerPicker: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1822" } });
  await measure(app, "1822 LayerPicker mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1822 LAYERPICKER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
