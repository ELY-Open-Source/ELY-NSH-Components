import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1378 OutputDevicePicker: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1378" } });
  await measure(app, "1378 OutputDevicePicker mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1378 OUTPUTDEVICEPICKER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
