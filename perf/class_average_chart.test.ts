import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1035 ClassAverageChart: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1035" } });
  await measure(app, "1035 ClassAverageChart mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1035 CLASSAVERAGECHART");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
