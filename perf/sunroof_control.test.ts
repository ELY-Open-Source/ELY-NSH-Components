import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1678 SunroofControl: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1678" } });
  await measure(app, "1678 SunroofControl mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1678 SUNROOFCONTROL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
