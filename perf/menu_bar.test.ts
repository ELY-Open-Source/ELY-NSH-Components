import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0168 MenuBar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0168" } });
  await measure(app, "0168 MenuBar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0168 MENUBAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
