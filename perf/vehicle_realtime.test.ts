import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1753 VehicleRealtime: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1753" } });
  await measure(app, "1753 VehicleRealtime theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
