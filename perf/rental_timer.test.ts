import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1770 RentalTimer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1770" } });
  await measure(app, "1770 RentalTimer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1770 RENTALTIMER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
