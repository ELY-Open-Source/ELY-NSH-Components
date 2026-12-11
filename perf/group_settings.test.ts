import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1902 GroupSettings: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1902" } });
  await measure(app, "1902 GroupSettings mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1902 GROUPSETTINGS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
