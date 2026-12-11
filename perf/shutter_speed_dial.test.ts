import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1448 ShutterSpeedDial: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1448" } });
  await measure(app, "1448 ShutterSpeedDial mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1448 SHUTTERSPEEDDIAL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
