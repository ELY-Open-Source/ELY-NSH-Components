import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1158 FeatureRequestBoard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1158" } });
  await measure(app, "1158 FeatureRequestBoard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1158 FEATUREREQUESTBOARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
