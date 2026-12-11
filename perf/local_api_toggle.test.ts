import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1614 LocalApiToggle: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1614" } });
  await measure(app, "1614 LocalApiToggle mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1614 LOCALAPITOGGLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
