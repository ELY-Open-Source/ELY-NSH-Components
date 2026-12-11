import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2324 WindFarmMap: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2324" } });
  await measure(app, "2324 WindFarmMap mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2324 WINDFARMMAP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
