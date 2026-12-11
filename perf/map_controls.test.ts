import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1806 MapControls: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1806" } });
  await measure(app, "1806 MapControls mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1806 MAPCONTROLS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
