import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2197 StationCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2197" } });
  await measure(app, "2197 StationCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2197 STATIONCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
