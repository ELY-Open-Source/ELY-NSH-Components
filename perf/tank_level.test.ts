import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2186 TankLevel: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2186" } });
  await measure(app, "2186 TankLevel theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
