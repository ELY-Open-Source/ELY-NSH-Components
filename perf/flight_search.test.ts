import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1786 FlightSearch: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1786" } });
  await measure(app, "1786 FlightSearch mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1786 FLIGHTSEARCH");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
