import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1025 IncidentReport: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1025" } });
  await measure(app, "1025 IncidentReport mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1025 INCIDENTREPORT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
