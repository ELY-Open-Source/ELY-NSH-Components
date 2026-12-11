import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2227 CycleTimeChart: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2227" } });
  await measure(app, "2227 CycleTimeChart mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2227 CYCLETIMECHART");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
