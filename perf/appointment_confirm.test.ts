import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0840 AppointmentConfirm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0840" } });
  await measure(app, "0840 AppointmentConfirm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0840 APPOINTMENTCONFIRM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
