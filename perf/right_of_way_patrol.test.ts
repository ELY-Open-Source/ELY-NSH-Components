import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2410 RightOfWayPatrol: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2410" } });
  await measure(app, "2410 RightOfWayPatrol mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2410 RIGHTOFWAYPATROL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
