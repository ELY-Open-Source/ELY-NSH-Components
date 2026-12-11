import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1514 RobotVacuum: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1514" } });
  await measure(app, "1514 RobotVacuum mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1514 ROBOTVACUUM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
