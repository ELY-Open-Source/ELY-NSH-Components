import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1233 BackupRestore: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1233" } });
  await measure(app, "1233 BackupRestore mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1233 BACKUPRESTORE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
