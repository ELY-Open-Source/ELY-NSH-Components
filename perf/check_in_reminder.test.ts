import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1834 CheckInReminder: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1834" } });
  await measure(app, "1834 CheckInReminder mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1834 CHECKINREMINDER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
