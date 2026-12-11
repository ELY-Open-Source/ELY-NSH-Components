import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1226 TableBrowser: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1226" } });
  await measure(app, "1226 TableBrowser mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1226 TABLEBROWSER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
