import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2359 BidCurveEditor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2359" } });
  await measure(app, "2359 BidCurveEditor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2359 BIDCURVEEDITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
