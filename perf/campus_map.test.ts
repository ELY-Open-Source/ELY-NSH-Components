import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1016 CampusMap: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1016" } });
  await measure(app, "1016 CampusMap mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1016 CAMPUSMAP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
