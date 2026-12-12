import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1674 SeatPosition: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1674" } });
  await measure(app, "1674 SeatPosition theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
