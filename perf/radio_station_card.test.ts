import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2009 RadioStationCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2009" } });
  await measure(app, "2009 RadioStationCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2009 RADIOSTATIONCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
