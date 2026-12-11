import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1209 IncidentCommand: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1209" } });
  await measure(app, "1209 IncidentCommand mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1209 INCIDENTCOMMAND");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
