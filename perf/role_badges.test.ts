import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1906 RoleBadges: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1906" } });
  await measure(app, "1906 RoleBadges mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1906 ROLEBADGES");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
