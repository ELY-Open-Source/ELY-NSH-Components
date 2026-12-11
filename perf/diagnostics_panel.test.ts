import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1612 DiagnosticsPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1612" } });
  await measure(app, "1612 DiagnosticsPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1612 DIAGNOSTICSPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
