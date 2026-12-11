import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1574 CostEstimate: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1574" } });
  await measure(app, "1574 CostEstimate mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1574 COSTESTIMATE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
