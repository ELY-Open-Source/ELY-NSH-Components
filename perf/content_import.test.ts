import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1006 ContentImport: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1006" } });
  await measure(app, "1006 ContentImport mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1006 CONTENTIMPORT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
