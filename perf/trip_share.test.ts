import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1739 TripShare: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1739" } });
  await measure(app, "1739 TripShare theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
