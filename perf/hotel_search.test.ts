import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1793 HotelSearch: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1793" } });
  await measure(app, "1793 HotelSearch mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1793 HOTELSEARCH");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
