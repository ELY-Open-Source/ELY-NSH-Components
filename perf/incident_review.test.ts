import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2639 IncidentReview: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2639" } });
  await measure(app, "2639 IncidentReview mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2639 INCIDENTREVIEW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
