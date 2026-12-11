import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1789 SeatMap: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1789" } });
  await measure(app, "1789 SeatMap mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1789 SEATMAP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
