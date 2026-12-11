import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0807 ThroughputChart: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0807" } });
  await measure(app, "0807 ThroughputChart mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0807 THROUGHPUTCHART");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
