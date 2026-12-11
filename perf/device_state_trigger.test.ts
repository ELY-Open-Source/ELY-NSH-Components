import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1584 DeviceStateTrigger: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1584" } });
  await measure(app, "1584 DeviceStateTrigger mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1584 DEVICESTATETRIGGER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
