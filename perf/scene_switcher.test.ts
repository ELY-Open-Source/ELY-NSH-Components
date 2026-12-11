import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1485 SceneSwitcher: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1485" } });
  await measure(app, "1485 SceneSwitcher mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1485 SCENESWITCHER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
