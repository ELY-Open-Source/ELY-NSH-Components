import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1660 PassengerScreen: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1660" } });
  await measure(app, "1660 PassengerScreen mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1660 PASSENGERSCREEN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
