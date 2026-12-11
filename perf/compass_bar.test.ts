import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2077 CompassBar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2077" } });
  await measure(app, "2077 CompassBar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2077 COMPASSBAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
