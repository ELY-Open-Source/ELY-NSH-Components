import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1992 AutoplayToggle: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1992" } });
  await measure(app, "1992 AutoplayToggle mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1992 AUTOPLAYTOGGLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
