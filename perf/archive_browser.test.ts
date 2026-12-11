import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1440 ArchiveBrowser: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1440" } });
  await measure(app, "1440 ArchiveBrowser mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1440 ARCHIVEBROWSER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
