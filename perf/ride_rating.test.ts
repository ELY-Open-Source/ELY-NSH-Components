import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1741 RideRating: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1741" } });
  await measure(app, "1741 RideRating mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1741 RIDERATING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
