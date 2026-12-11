import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1716 ServiceBooking: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1716" } });
  await measure(app, "1716 ServiceBooking mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1716 SERVICEBOOKING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
