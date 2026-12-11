import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1524 DeviceTile: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1524" } });
  await measure(app, "1524 DeviceTile mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1524 DEVICETILE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
