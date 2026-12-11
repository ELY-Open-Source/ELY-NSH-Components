import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1323 KeyZoneMap: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1323" } });
  await measure(app, "1323 KeyZoneMap mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1323 KEYZONEMAP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
