import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2520 SocialBenefits: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2520" } });
  await measure(app, "2520 SocialBenefits mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2520 SOCIALBENEFITS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
