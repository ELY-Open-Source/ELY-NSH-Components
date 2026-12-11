import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2482 TollPlaza: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2482" } });
  await measure(app, "2482 TollPlaza mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2482 TOLLPLAZA");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
