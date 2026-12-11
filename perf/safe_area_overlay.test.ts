import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1401 SafeAreaOverlay: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1401" } });
  await measure(app, "1401 SafeAreaOverlay mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1401 SAFEAREAOVERLAY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
