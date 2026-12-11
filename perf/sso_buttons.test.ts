import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1046 SsoButtons: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1046" } });
  await measure(app, "1046 SsoButtons mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1046 SSOBUTTONS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
