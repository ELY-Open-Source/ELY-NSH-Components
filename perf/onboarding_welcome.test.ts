import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0570 OnboardingWelcome: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0570" } });
  await measure(app, "0570 OnboardingWelcome mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0570 ONBOARDINGWELCOME");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
