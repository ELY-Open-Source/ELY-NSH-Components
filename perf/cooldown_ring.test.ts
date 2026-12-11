import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2082 CooldownRing: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2082" } });
  await measure(app, "2082 CooldownRing mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2082 COOLDOWNRING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
