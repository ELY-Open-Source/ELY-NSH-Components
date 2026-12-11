import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0775 LaneRateTable: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0775" } });
  await measure(app, "0775 LaneRateTable mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0775 LANERATETABLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
