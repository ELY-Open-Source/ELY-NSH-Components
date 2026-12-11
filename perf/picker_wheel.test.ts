import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0297 PickerWheel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0297" } });
  await measure(app, "0297 PickerWheel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0297 PICKERWHEEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
