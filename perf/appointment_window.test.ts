import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0776 AppointmentWindow: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0776" } });
  await measure(app, "0776 AppointmentWindow mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0776 APPOINTMENTWINDOW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
