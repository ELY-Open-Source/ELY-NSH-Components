import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0929 CaregiverShare: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0929" } });
  await measure(app, "0929 CaregiverShare mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0929 CAREGIVERSHARE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
