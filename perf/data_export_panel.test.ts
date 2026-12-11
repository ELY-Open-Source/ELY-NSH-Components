import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1132 DataExportPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1132" } });
  await measure(app, "1132 DataExportPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1132 DATAEXPORTPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
