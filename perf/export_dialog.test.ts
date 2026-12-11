import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1380 ExportDialog: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1380" } });
  await measure(app, "1380 ExportDialog mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1380 EXPORTDIALOG");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
