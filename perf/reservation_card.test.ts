import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1827 ReservationCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1827" } });
  await measure(app, "1827 ReservationCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1827 RESERVATIONCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
