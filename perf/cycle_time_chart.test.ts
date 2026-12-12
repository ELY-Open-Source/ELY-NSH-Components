import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2227 CycleTimeChart: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2227" } });
  await measure(app, "2227 CycleTimeChart theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
