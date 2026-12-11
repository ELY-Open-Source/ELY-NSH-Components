import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0841 AppointmentCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0841" } });
  await measure(app, "0841 AppointmentCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0841 APPOINTMENTCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
