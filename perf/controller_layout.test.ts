import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2099 ControllerLayout: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2099" } });
  await measure(app, "2099 ControllerLayout mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2099 CONTROLLERLAYOUT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
