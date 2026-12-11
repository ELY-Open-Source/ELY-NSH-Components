import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1825 TripCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1825" } });
  await measure(app, "1825 TripCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1825 TRIPCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
