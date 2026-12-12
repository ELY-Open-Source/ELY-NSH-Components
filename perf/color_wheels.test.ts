import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1406 ColorWheels: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1406" } });
  await measure(app, "1406 ColorWheels theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
