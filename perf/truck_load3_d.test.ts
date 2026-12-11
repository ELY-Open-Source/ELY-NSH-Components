import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0762 TruckLoad3D: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0762" } });
  await measure(app, "0762 TruckLoad3D mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0762 TRUCKLOAD3D");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
