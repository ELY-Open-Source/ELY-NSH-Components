import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0833 ConsentFormSign: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0833" } });
  await measure(app, "0833 ConsentFormSign mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0833 CONSENTFORMSIGN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
