import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1690 ParkingAssist: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1690" } });
  await measure(app, "1690 ParkingAssist theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
