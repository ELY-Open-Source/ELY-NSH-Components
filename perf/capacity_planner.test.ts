import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2239 CapacityPlanner: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2239" } });
  await measure(app, "2239 CapacityPlanner theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
