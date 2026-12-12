import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2271 IncidentInvestigation: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2271" } });
  await measure(app, "2271 IncidentInvestigation theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
