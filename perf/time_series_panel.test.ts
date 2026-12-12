import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1198 TimeSeriesPanel: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1198" } });
  await measure(app, "1198 TimeSeriesPanel theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
