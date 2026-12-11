import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2419 AppointmentGov: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2419" } });
  await measure(app, "2419 AppointmentGov mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2419 APPOINTMENTGOV");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
