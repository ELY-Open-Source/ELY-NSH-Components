import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2464 SituationReport: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2464" } });
  await measure(app, "2464 SituationReport mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2464 SITUATIONREPORT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
