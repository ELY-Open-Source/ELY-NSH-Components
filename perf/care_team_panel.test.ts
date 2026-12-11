import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0873 CareTeamPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0873" } });
  await measure(app, "0873 CareTeamPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0873 CARETEAMPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
