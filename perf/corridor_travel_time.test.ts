import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2487 CorridorTravelTime: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2487" } });
  await measure(app, "2487 CorridorTravelTime mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2487 CORRIDORTRAVELTIME");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
