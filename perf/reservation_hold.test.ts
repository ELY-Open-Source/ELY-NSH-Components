import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1776 ReservationHold: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1776" } });
  await measure(app, "1776 ReservationHold mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1776 RESERVATIONHOLD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
