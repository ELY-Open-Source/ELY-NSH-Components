import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1643 WaypointList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1643" } });
  await measure(app, "1643 WaypointList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1643 WAYPOINTLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
