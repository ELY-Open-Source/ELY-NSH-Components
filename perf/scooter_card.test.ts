import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1768 ScooterCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1768" } });
  await measure(app, "1768 ScooterCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1768 SCOOTERCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
