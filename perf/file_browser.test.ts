import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0250 FileBrowser: mounts and switches themes", async () => {
  const app = await open("../App.tsx");
  await measure(app, "0250 FileBrowser mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0250 FILEBROWSER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
