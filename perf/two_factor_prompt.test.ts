import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0467 TwoFactorPrompt: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0467" } });
  await measure(app, "0467 TwoFactorPrompt mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0467 TWOFACTORPROMPT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
