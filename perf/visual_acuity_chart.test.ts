import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0889 VisualAcuityChart: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0889" } });
  await measure(app, "0889 VisualAcuityChart theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
