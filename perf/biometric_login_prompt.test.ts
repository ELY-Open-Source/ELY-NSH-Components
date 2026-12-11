import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0577 BiometricLoginPrompt: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0577" } });
  await measure(app, "0577 BiometricLoginPrompt mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0577 BIOMETRICLOGINPROMPT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
