import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1607 DeviceRename: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1607" } });
  await measure(app, "1607 DeviceRename mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1607 DEVICERENAME");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
