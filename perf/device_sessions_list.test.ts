import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0468 DeviceSessionsList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0468" } });
  await measure(app, "0468 DeviceSessionsList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0468 DEVICESESSIONSLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
