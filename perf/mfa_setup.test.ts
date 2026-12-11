import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1051 MfaSetup: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1051" } });
  await measure(app, "1051 MfaSetup mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1051 MFASETUP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
