import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1822 LayerPicker: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1822" } });
  await measure(app, "1822 LayerPicker theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
