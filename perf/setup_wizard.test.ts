import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1060 SetupWizard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1060" } });
  await measure(app, "1060 SetupWizard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1060 SETUPWIZARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
