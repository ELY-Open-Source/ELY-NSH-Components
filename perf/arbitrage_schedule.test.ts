import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2347 ArbitrageSchedule: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2347" } });
  await measure(app, "2347 ArbitrageSchedule mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2347 ARBITRAGESCHEDULE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
