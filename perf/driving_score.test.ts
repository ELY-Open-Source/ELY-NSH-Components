import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1722 DrivingScore: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1722" } });
  await measure(app, "1722 DrivingScore mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1722 DRIVINGSCORE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
