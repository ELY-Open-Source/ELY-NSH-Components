import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1151 IncidentBanner: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1151" } });
  await measure(app, "1151 IncidentBanner mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1151 INCIDENTBANNER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
