import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2271 IncidentInvestigation: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2271" } });
  await measure(app, "2271 IncidentInvestigation mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2271 INCIDENTINVESTIGATION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
