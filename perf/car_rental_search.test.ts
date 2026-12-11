import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1800 CarRentalSearch: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1800" } });
  await measure(app, "1800 CarRentalSearch mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1800 CARRENTALSEARCH");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
