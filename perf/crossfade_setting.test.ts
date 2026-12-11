import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1376 CrossfadeSetting: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1376" } });
  await measure(app, "1376 CrossfadeSetting mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1376 CROSSFADESETTING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
