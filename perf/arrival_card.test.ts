import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1651 ArrivalCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1651" } });
  await measure(app, "1651 ArrivalCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1651 ARRIVALCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
