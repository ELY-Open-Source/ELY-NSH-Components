import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0260 ColorPicker: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0260" } });
  await measure(app, "0260 ColorPicker mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0260 COLORPICKER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
