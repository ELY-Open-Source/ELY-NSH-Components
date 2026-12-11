import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1600 DeviceDetail: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1600" } });
  await measure(app, "1600 DeviceDetail mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1600 DEVICEDETAIL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
