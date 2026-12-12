import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0807 ThroughputChart: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0807" } });
  await measure(app, "0807 ThroughputChart theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
