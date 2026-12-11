import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1871 ShareButton: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1871" } });
  await measure(app, "1871 ShareButton mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1871 SHAREBUTTON");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
