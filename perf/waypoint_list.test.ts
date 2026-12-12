import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1643 WaypointList: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1643" } });
  await measure(app, "1643 WaypointList theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
