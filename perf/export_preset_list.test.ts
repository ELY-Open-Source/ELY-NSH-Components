import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1475 ExportPresetList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1475" } });
  await measure(app, "1475 ExportPresetList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1475 EXPORTPRESETLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
