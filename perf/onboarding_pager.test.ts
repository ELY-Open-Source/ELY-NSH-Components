import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0300 OnboardingPager: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0300" } });
  await measure(app, "0300 OnboardingPager mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0300 ONBOARDINGPAGER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
