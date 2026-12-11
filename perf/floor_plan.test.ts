import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1523 FloorPlan: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1523" } });
  await measure(app, "1523 FloorPlan mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1523 FLOORPLAN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
