import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1406 ColorWheels: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1406" } });
  await measure(app, "1406 ColorWheels mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1406 COLORWHEELS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
