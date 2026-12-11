import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2445 BuildingInfo: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2445" } });
  await measure(app, "2445 BuildingInfo mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2445 BUILDINGINFO");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
