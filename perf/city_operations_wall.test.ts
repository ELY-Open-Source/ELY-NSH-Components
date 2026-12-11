import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2432 CityOperationsWall: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2432" } });
  await measure(app, "2432 CityOperationsWall mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2432 CITYOPERATIONSWALL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
