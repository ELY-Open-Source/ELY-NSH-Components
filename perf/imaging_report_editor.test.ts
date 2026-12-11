import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0884 ImagingReportEditor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0884" } });
  await measure(app, "0884 ImagingReportEditor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0884 IMAGINGREPORTEDITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
