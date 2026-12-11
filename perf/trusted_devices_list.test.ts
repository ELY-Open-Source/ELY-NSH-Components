import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0583 TrustedDevicesList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0583" } });
  await measure(app, "0583 TrustedDevicesList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0583 TRUSTEDDEVICESLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
