import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1993 ParentalRating: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1993" } });
  await measure(app, "1993 ParentalRating mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1993 PARENTALRATING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
