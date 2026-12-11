import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2474 IncidentDetection: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2474" } });
  await measure(app, "2474 IncidentDetection mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2474 INCIDENTDETECTION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
