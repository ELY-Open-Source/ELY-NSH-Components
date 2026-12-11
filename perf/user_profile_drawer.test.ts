import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1089 UserProfileDrawer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1089" } });
  await measure(app, "1089 UserProfileDrawer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1089 USERPROFILEDRAWER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
